# Ideas proven on V7's translation, to try on the direct draws (user, 2026-12-26)

"Probably lot of the ideas you successfully made on the translation can be applied as optimizations to this game patches later on, keep them noted."

How to use it: after V7 draws directly and has a baseline. One idea = one switch = one traced drive; repeats only in the sweep.
**Nothing here is assumed better than what the direct renderer (Hustler's) already does.** "Theirs" was read in the source, not measured. Numbers are V7's, on the translator, unless said otherwise.

## A. Work on the game's own code: independent of how it draws, moves over as it is
| idea | on V7 | theirs | to do |
|---|---|---|---|
| Title cuts (`LARP_TITLE_CUTS`: skin bones 8 at a time, triangles, occluders, spot lights, spheres, key lookups, sound filters) | off the game e.g. sound filters 902 -> 442 ns and 533 -> 267 ns a call, spheres 4.1 -> 1.95 ns | `engine/bones.rs` (waiting for bones), nothing like the rest found | try as is; each checks the game's bytes first and stays out if they were changed |
| Counting with `lock add` instead of a compare loop (44 places), fast tan, AVX2 scans | from LMB 0.8.1, on in V7 | not found | as is |
| Frame memory from each thread's own block (`LARP_FRAME_BLOCKS`) | off the game 1,257-1,529 -> 23-30 ns a piece with 12 threads | not found; their frame heaps' turn is hooked (`turns.rs`) | check it against `turns.rs` and `cached.rs` before switching on: both care who wrote what |
| Look a moment before sleeping, job workers | `LARP_JOB_LOOK_US` | **they have it** (`engine/jobs.rs`, `LARP_PC_JOB_LOOK`) | measure one against the other, never both |
| Waiting to put into a queue asleep, not turning | `title_opt/queue_put.rs` | **they have it** (`engine/queue_put.rs`) | same |
| Unloaded things linger some seconds (`LARP_LINGER_S`) | in v7li, sweep lis: 487 -> 463 ms CPU a frame together with the zlib check | their pool keeps 256 MiB filled (`streamed.rs`) | our version watches V7's memory books: needs their `card_memory_used` |

## B. Sound, unpacking, building
| idea | on V7 | theirs | to do |
|---|---|---|---|
| clang-cl for Opus and libdeflate | libdeflate 2-4% less time on the title's streams; whole game 1,529 -> 1,511 Mcycles a frame | default compiler (cl.exe) | V7's crates stay in use |
| Repeated XMA frames, reverb tail | `again.rs`, `dsp/tail.rs` | own sound crate with 3 threads (`hustler-sound`) | V7's stays; compare once in a drive |
| Unpacked data kept on the SSD, checked once | `LARP_DSTORAGE_STORE_ZLIB=1`: 445 -> 419-432 ms CPU a frame | **they have a store for textures** (`system/store.rs`), zlib not kept as far as read | add zlib blocks to their store, check once |
| codegen-units = 1, target-cpu=native | in V7's release profile | fat LTO, no cgu=1 | V7's profile applies |

## C. From the translation itself: the principle moves, the code does not
| principle | on V7 | theirs | where it could apply |
|---|---|---|---|
| Send only what changed (AES marks, page marks, `LARP_OBJECT_CHANGED`, heap uploads) | default in V7 | copies exactly what the engine says is done, 17 MiB a frame (`cached.rs`) | skip copies whose bytes the card has already: count first how many repeat |
| Wide steps when comparing, hashing, copying (AVX2) | default in V7 | `cached.rs` has some, others plain | `recorder.rs` state compare, `rows.rs`, `views.rs`: profile, then bench off the game (`bindbench.sh` way) |
| Ask memory for what comes next, early | helped in single places, "ahead" variants brought nothing | not looked at | only where a trace shows misses |
| Look short, then sleep; one waker for one sleeper | locks 30 us | mixed | their locks in `recorder`, `submit`, `views` if a trace shows sleeping |
| No false sharing: a counter each thread has itself | shared counters 97 -> 9 ns | not looked at | their many `AtomicU64` counts in hot calls |
| Memory remaps beside the drawing queue | rows of waits 36 -> 0, fps the same | **they have it** (`mapper.rs`, own thread and queue) | nothing |
| Card heaps and lists made ready ahead | default in V7 | **they have it for lists** (`Submission::make_ready`) | heaps: check for long frames |
| Memory given back only while the card works, never mid-submit (user's rule) | `HeapRelease`, one batch | releases in `space.rs` / `given_back.rs`, not looked at | check when theirs falls |
| Unused passes left out (depth twins, unchanged stencil, empty mesh draws) | depth twins cost 0.8 ms of card time a frame | no twins at all as far as read | empty mesh draws: check |

## D. The card
| idea | on V7 | theirs | to do |
|---|---|---|---|
| RX 6800 shaders with fewer registers (`shader-replace-v7`, ~110 programs), register-spill work in the translator | in the play build | pack made by their translator, `rdna2` forms | `make-pack --written`, or make the pack with V7's translator; pictures beside speed |
| Even frame-generation beat (`LARP_XEFG_SMOOTH_MS=12`, present thread) | in the play settings | **own pacing** (`screen_paced.rs`, `screen_steps.rs`) | compare the beat with `pace.py`, target: exactly half way |
| 2 MiB pages for the game's data and code | default in V7 | not found | V7's loader does it, applies |

## E. Ideas still open on both (user's wishes)
- Textures from the SSD to the card without the CPU between: the direct renderer already reads into its own upload memory (`render::landing`), so GPU decompression has one clear place to go.
- Joining small submissions; async compute; Haswell patches for console instructions stay in V7's loader.

## F. Next, by the owner (12/26): the card
- **Work done twice on the card, ray tracing first:** structures built, copied and compacted again, top levels each frame, depth twins; in direct drawing "structures for rays" took 2.5 ms a frame (run 755e4414) and 748 of 3,766 were made smaller by a second pass. List every pass that makes something already there.
- **Texture loading:** drops at the start and when the camera begins to move. To prove first: long frames beside the arrival of textures (`pictures anew`, tile mappings, copies), then remove the wait itself.

## 12/26 12:35 - Reading the store of unpacked data (measured off-game, NOT taken)

Trace ddE: 290 ms a second (about 10 ms a frame) go into Windows' ReadFile, 64 of them copying, the rest finding pages for its file cache.
Same 8,579 random reads of ~130 KB from the real store, 6 threads, processor time by cycles:
- ordinary: 38 us a read from the disk, 72 us from Windows' cache; 0.14 s for 1.1 GB when cached;
- past Windows' cache (no buffering): 49-57 us, but this SSD gives only ~750 MB/s for such reads whatever the number of threads (8-9 GB/s from the cache): loading would get slower;
- file shown in memory: 177 us the first time, 20-24 us again. About 30% of reads are repeats, so it loses;
- a cache of our own in RAM: saves ~55 us on 3 of 10 reads and costs a copy (~20 us) on the other 7: nothing left.
Conclusion: only reading LESS helps (what is still on the card or in the title's memory). Do not repeat.

## G. The card's queues (user, 12/26 evening: "make the most use of the card")

Read from Windows' counters while the owner played v7dg at 4K (8 s): 3D 80.5%, Compute 0 25.1% (XeSS's picture between), Copy 0.7%; **Compute 1, Compute 3, High Priority Compute, High Priority 3D, the second Copy: 0**. Script: `Get-Counter '\GPU Engine(*)\Utilization Percentage'`, by `engtype`.
In a drive at 1440p (`cs3`) the 3D queue is full (28.7 of 28.7 ms) while the card draws 120 W of 200: the queue is full, its units are not. All of the game's own work, 3,000 dispatches a frame too, is on that one queue.

| Idea | What it could give | State |
|---|---|---|
| Structures for rays on a compute queue beside shadows and the G-buffer | up to 1.8 ms a frame off the 3D queue; the pairing NVIDIA's async guide names | not begun: find where in the frame they are read first |
| The title's own async compute in direct drawing (`LARP_SUBRENDER_WORKERS=5` leaves it on) | unknown; on the older path it did not help | one lap, no code |
| Lighter waits (62794ae1) | 1 to 2 ms expected | written, tested off the game, no lap |
| Finer textures' copies spread over frames (after Tequila's cap) | 5.5 -> ~1.4 ms of copying a frame where the camera begins to move | written, tests not run |
| 52 ray-tracing programs of ours with fewer registers that `v7g.pack` leaves out (they read the console's structure) | not measured; the rest of the register work (~98 programs) is in the pack | rewrite how they fetch the triangle |
| Copies and "lists of our own" still on the 3D queue | 0.45 and 0.8 ms | look which may go elsewhere |

No use for us: True Audio (convolution; two thirds of our sound time is decoding), Video Codec / JPEG (H.264, HEVC, AV1, JPEG only: not the game's zlib or BCPack), Timer, Security. High-priority queues do not add speed: they push the drawing aside.

## H. The frame by name (12/26 18:20, read off the logs while the owner played)

`victory-cache\shader-names.txt` has the title's own name, the group size and the log's hash of all 19,089 programs (`scripts\shader_names_table.exe <created-shaders.bin>`), so every `cs=...` in a log can be named: `grep <hash> shader-names.txt`. `scripts\card_by_system.py <timed run> 3` adds a lap up by system. Direct drawing, drive at night, 720p, lap 08bea3ef, ms a frame:
```
3 reports, the graphics queue worked 23.94 ms a frame
  4.72  Draws: G-buffer                            
  3.88  too small to be named                      
  2.03  Ours: structures for rays                  
  1.78  Draws: the rest                            
  1.48  Ray tracing, reflections and shared        CS_Raytra
  1.45  Irradiance cache (GI)                      CS_Irradi
  1.39  Screen probes (GI)                         CS_Primar
  1.13  Draws: shadow maps and depth alone         
  1.05  Lights and materials                       CS_Gather
  0.92  Culling for draws                          CS_BatchC
  0.88  Clouds, fog, volumes                       CS_Gather
  0.78  Ours: lists of our own                     
  0.68  Picture (bloom, exposure, depth copies)    CS_Comput
  0.48  Other compute                              CS_Varian
  0.44  Ours: copies                               
  0.29  Ours: back to the layouts between lists    
  0.29  Ours: clears                               
```
- **Could go to a free compute queue** (they read little or nothing of this frame's drawing, to be checked one by one): structures for rays, the irradiance cache, clouds and volumes. Together about 4 ms of 23. The title has an async queue of its own for a set of these: see first what it puts there (`LARP_SUBRENDER_WORKERS=5`).
- `CS_BatchCullInitArgs` runs 44 times, `CS_InitBatchCullDispatchArgs` 32 times and `CS_RaytracingResolve` about 40 times a frame, each tiny, each with a wait behind it: the lighter waits (62794ae1) count most there.

### H.1 The title's own async compute: why it is off, and what is known (12/26 18:35)
- Direct drawing supports it: the hooks `async_dispatch*` record into a compute list, `submit.rs` has a compute queue. Our recording threads turn it off: each thread would need a second context, and the title has 12 places for contexts in all. Five threads with async take 11, eight threads take 9 without (`apps/larp/src/subrender.rs`, patch "async compute's switch").
- Measured once on the OLDER path (kj1, 12/24, 2 and 1 drives): five recorders with it 33.9 real fps, the same five without 33.2: **+0.7 fps from the queue itself**. It lost only because five recorders were slower than eight (36.1).
- In direct drawing the card is the limit (28.6 of 29.6 ms), not the recording, so five recorders may cost less there. One lap each: `LARP_SUBRENDER_WORKERS=5`, and the same with async compute off, against eight.
- If the queue gains and five recorders lose: give a second context only to the threads that record phases with async work.
