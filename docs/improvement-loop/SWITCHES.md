# The switches we tested, and what came of it

[FLAGS.md](FLAGS.md) says where to begin. This page is the long list, so that nobody has to test the same thing twice, and so that you can see which of our choices may be **wrong for your PC**. All of it is from one PC (18 cores with 36 threads, held at 2.3 GHz on purpose, RX 6800 16 GB, 64 GB RAM) unless it says otherwise. fps are real frames; numbers of different rows are from different days and do not add up.

`*` = `loop.ps1 improve` tries it. *On* and *off* are what the build does if you set nothing.

## Set for a PC with many cores: try the other value

| Switch | If you set nothing | What we found | Try |
|---|---|---|---|
| `LARP_DRIVER_CORES` | off | The driver's own compile threads ("D3D Background Thread") held on so many processors. No difference on a Radeon, where they had nothing to do in play: 35.8 against 35.7 fps | **Try with care on NVIDIA:** crowded into one corner they starve, and whoever waits for them stands still. Tequila did so by default; players there went from 47 frames over 50 ms to 0 with `LARP_DRIVER_THREADS=0`, which is its name in `native/` too and off here unless set to `1` |
| `LARP_DEFER_LISTS` * | on | Large gain here: drawing lists are written down and translated by eight threads. **But:** a tester with a Ryzen 7 5700G (16 threads) and an RTX 3060 measured 20 to 25% *less* fps with it, on an earlier version. Kept on an RX 7900 XTX with a Ryzen 7 9800X3D (16 threads), usual renderer: 34.6 to 34.8 fps, 1% low 29.1 to 29.3, processor 225.7 to 215.5 ms a frame (3 laps each, noise 0.1 fps; picture not compared yet) | `0` with 16 threads and fewer. The first thing to try |
| `LARP_THIN_THREADS` * | by cores: 2 to 8 | 12: 1% low 25 to 26 instead of 23.5, same average. On an RX 7900 XTX with a Ryzen 7 9800X3D (16 threads), usual renderer, 4 was worse than the default: fps 35.0 to 34.9, 1% low 30.2 to 28.4, 0.1% low 27.1 to 21.1, frames over 50 ms 0.0 to 0.7 (3 laps each, noise 0.1 fps) | 12 from 24 threads on; fewer than the default if one thread is at 100% |
| `LARP_SUBRENDER_WORKERS` * | by cores, 8 from 16 threads | 6, 7 and 8 were level. On an RX 7900 XTX with a Ryzen 7 9800X3D (16 threads): 6 and 7 were no change against 8 (3 laps each, noise 0.1 fps) | 6, 7 |
| `LARP_LIST_SPLIT` * | 40 | A long list is cut so that more threads can share it | `0` with few cores |
| `LARP_LOCK_SPIN_US`, `LARP_MIPS_SPIN_US` * | 30, 30 | A thread looks for a lock that long before it sleeps. Saves wake-ups, costs processor time | `0` for both with few cores |
| `LARP_JOB_SPREAD` * | off | 5 and 30 us: about 1 fps more in two drives, but the waits it aimed at did not change, so we left it off. On an RX 7900 XTX with a Ryzen 7 9800X3D (16 threads): 30 was worse (1% low 29.6 to 29.1, 0.1% low 26.1 to 22.9, frames over 50 ms 0.0 to 0.3) | `30` |
| `LARP_JOIN_WAKE` * | off | No clear gain | `1` |
| `LARP_JOB_SHARE`, `LARP_JOB_LOOK_US`, `LARP_JOB_ORDER` | the game's own | How the game wakes its workers. No gain we could repeat | - |
| `LARP_HEAP_PASS_AHEAD` * | 2 | A wait of 5 ms fell to 1.3 in traces, same average | `0` with few cores |
| `LARP_DSTORAGE_WORKERS` * | by cores and RAM | 8, 12 and 20 were level | `4` with few cores |
| `LARP_IN_WORLD_PIPELINE_WORKERS` * | 1 to 3 | We use 4 | `1` if new shaders make it hitch |
| `LARP_SUBMIT_AHEAD` * | on | Work is handed to the card by a thread of its own | `0` |

## Set for 16 GB on the card and 64 GB of RAM

| Switch | If you set nothing | What we found | Try |
|---|---|---|---|
| `LARP_LARGE_HEAP_MB` * | off | 2 MiB pages: 1.5 to 3% less processor time. The Radeon native renderer wrote 685 MB of the 6 GB. Needs the right to lock pages | usual renderer `6144` from 32 GB on, Radeon native renderer `1024` |
| `LARP_LARGE_TITLE_HEAPS`, `LARP_LARGE_CODE_PAGES` | on; data only | The same for the game's own memory: 38.0 against 37.8 fps | `0` if RAM is short |
| `LARP_INFLATE_CACHE_MB` * | by RAM: 2048 from 48 GB on, 512, 192 | Unpacked files kept in RAM (usual renderer only). 2 GB against 12, with the store on the SSD: 37.6 against 37.2 fps, fewer long frames, 10 GB less RAM. On an RX 7900 XTX with a Ryzen 7 9800X3D (16 threads, 32 GB): 2048 was worse (1% low 29.2 to 23.6, 0.1% low 24.2 to 8.4, longest frame 44 to 129 ms, frames over 50 ms 0.3 to 2.0) | 256 with 16 GB, 2048 with 64 |
| `LARP_UPLOAD_READY_MB` * | 1024, less if little is free | Memory for uploads made in the menu, not during play | `0` with 16 GB |
| `LARP_LINGER_S`, `LARP_LINGER_KINDS` * | 8 s; 5,29 | What the game lets go stays 8 s longer: more than half came back within 20 s | `0` with 16 GB |
| `LARP_XMA_CACHE_MB` | 192 | Decoded sound kept | `64` with 16 GB |
| `LARP_ALIAS_SHARE` * | by the card's memory | Resources that share memory in the game share it here too | `1` with 8 GB on the card |
| `LARP_RESIDENCY_PRIORITY`, `LARP_RESIDENCY_TUNE`, `LARP_PAGING_SHED` | on | What Windows may push out of a full card last. No effect here, we have room | Tell us from an 8 GB card |
| `LARP_KEEP_GRAPHICS_PIPELINES` | some | `1` keeps all compiled programs: up to 12 GB of RAM | Not with 16 GB |
| `LARP_STREAM_CATEGORIES` | off | `200` changed nothing: the budgets were not the limit | - |
| `LARP_HEAP_DIRECT`, `LARP_OBJECT_DIRECT` * | off | The processor writes into the card's memory (needs Resizable BAR). Level and slower: 27.9 against 29.4 fps for the second | `LARP_HEAP_DIRECT=1` on PCIe 4 or 5; ours is PCIe 3 |

## Copies to the card and handing over (usual renderer)

| Switch | If you set nothing | What we found |
|---|---|---|
| `LARP_HEAP_UNCHANGED`, `LARP_OBJECT_CHANGED`, `LARP_TRANSIENT_USED`, `LARP_TAKEN_TWIN` | on | Only new bytes go up: 17 to 5 MB a frame. `0` sends all: use it to find out whether a flicker comes from here |
| `LARP_UNLOCK_SKIP_UNCHANGED` | off | An older form of it. Rejected: the check cost more |
| `LARP_SNAPSHOT_SCATTER` * | on | We play with `0`, copies one by one, without a gain we could prove |
| `LARP_SEND_AS_PREPARED_PARTS`, `_MIN_WEIGHT` * | 2 or 3; 256, or 512 up to 16 threads | 4 (the most it takes) and 64: the card waits less between pieces. On an RX 7900 XTX with a Ryzen 7 9800X3D (16 threads): kept by RAM only, 13.9 to 12.5 GB; fps, 1% low and frames over 50 ms flat or slightly worse (3 laps each) |
| `LARP_SEND_AS_PREPARED_MAX_INFLIGHT` | 2 | 3 was level |
| `LARP_HEAP_GAP`, `LARP_HEAP_GAP_KB` | 32 MiB in all | Joining copies that lie close to each other. Needed; larger was not better |
| `LARP_HEAP_PULL` | 1 | The card fetches what the game wrote by itself; `0`: the processor copies it first |
| `LARP_OWNED_EARLY`, `LARP_OWNED_EARLY_KB`, `LARP_HEAP_EARLY_IDLE` * | off | Copies sent ahead: a wait of 1.5 ms fell to 1.0 to 1.2, same fps |
| `LARP_PRELUDE_UPLOADS` | by card | Uploads in the same call as the drawing: level here |
| `LARP_COPY_WAIT_SPIN_US` | off | Moved the wait, did not remove it |
| `LARP_HEAP_SCATTER`, `LARP_EARLY_COPY_KB`, `LARP_CARD_PRELUDE`, `LARP_COPY_SLAB_BINS`, `LARP_QUEUE_COALESCE`, `LARP_OBJ_EARLY`, `LARP_OBJ_DEDUP_UPLOADS`, `LARP_CBV_SCRATCH_REUSE`, `LARP_CLAMP_HOIST`, `LARP_SUBMIT_EARLY`, `LARP_OPT_RELEASE_HELD`, `LARP_DEFER_CLOSE`, `LARP_THIN_SUBMIT_HELP`, `LARP_HEAP_HELD_SET`, `LARP_MIPS_LATER`, `LARP_STRIPED_SWEEP`, `LARP_SAFECOPY_COMPACT`, `LARP_STENCIL_SAME` | off | One to six drives each: level or slower. Off for that reason |
| `LARP_ASYNC_COMPUTE` * | on | The game's own work on the compute queue. Try `0` if your card gives errors or hitches. On an RX 7900 XTX with a Ryzen 7 9800X3D (16 threads): no change (35.0 to 34.9 fps, 1% low 29.7 to 30.1), with the CPU clock 7.3% apart between laps |

## Work saved on the processor: on by default, no reason to touch

Same results to the bit, measured in nanoseconds a call, mostly under 1% each. They can be switched off to look for a fault.

`LARP_FEED_SHARDS` (32), `LARP_GLOBAL_TABLES_APART`, `LARP_MIPS_LAND_APART`, `LARP_FORGET_QUIET`, `LARP_SHAPE_SLIM`, `LARP_KNOWN_SRV`, `LARP_OWN_VIEWS` (Radeon), `LARP_TABLE_READS_PLAIN`, `LARP_DEFER_UNREAD`, `LARP_BIND_CUTS`, `LARP_PLAN_AHEAD`, `LARP_FAST_HEAP_TABLES`, `LARP_FRAME_BLOCKS` (16 KB), `LARP_CARD_HEAPS_AHEAD`, `LARP_INFLATE_KEEP_CLOSED`, `LARP_TEXTURE_ASYNC_UPLOAD`, `LARP_TITLE_BORROWED`, `LARP_DSP_TAIL`.

Tried and **off** because they cost as much as they saved: `LARP_STAND_PREFETCH`, `LARP_TABLE_AHEAD`, `LARP_TRANSIENT_TABLE_CACHE` (4% found), `LARP_PROMOTED_STAGE_CACHE` (4% found), `LARP_VIEW_CACHE_HOST_KEY`, `LARP_INFLATE_ASK_FIRST`, `LARP_QUEUE_PUT_WAKE`, `LARP_FAST_SCAN_4D9D9F0`, `LARP_RT_COLLECTOR_PREFETCH`.

## Shaders and rays

Switches that change the translation give every program a new key: the next start compiles for a long time. Do not mix them into a comparison of something else.

| Switch | If you set nothing | What we found |
|---|---|---|
| `LARP_RDNA2_TUNING`, `LARP_LOOP_TAILS`, `LARP_LOOP_EXIT`, `LARP_DEAD_OLD`, `LARP_REMAKE_FAR`, `LARP_AMD_FAST_FP`, `LARP_CSE_LOCAL` | on for RX 6000 | Registers: 52 programs that did not fit became 9. No fps on our route. RX 7000 and 9000: open, see [shader-register-pressure.md](../development/shader-register-pressure.md) |
| `LARP_SHADER_PROFILES` | a built-in list | How single programs are compiled, chosen by hash |
| `LARP_RT_SLAB_HEAPS` * | on | `0`: 1% low 23.2 against 22.3. On an RX 7900 XTX with a Ryzen 7 9800X3D (16 threads): small but consistent on stutter, 1% low 27.8 to 29.5, 0.1% low 19.3 to 24.6, longest frame 59 to 42 ms, frames over 50 ms 1.0 to 0.3, fps 34.8 to 35.0 (3 laps each) |
| `LARP_RT_FAST_TRACE`, `LARP_RT_ONE_BUILD`, `LARP_RT_SCOPED_BARRIERS` | on, off, on | No effect either way |

## Generated pictures

| Switch | If you set nothing | What we found |
|---|---|---|
| `LARP_XEFG_QUEUE` * | own queue where the card can | 3.7 to 2.0 ms of the card a frame |
| `LARP_XEFG_PRESENT_THREAD`, `LARP_XEFG_SMOOTH_MS` * | off | `1` and `12`: pictures at an even beat. The largest difference by eye. Costs some delay |
| `LARP_XEFG_QUEUE_PRIORITY` | high | `normal`: level |
| `LARP_XEFG_KEEP_INPUTS`, `LARP_XEFG_KEEP_PICTURE`, `LARP_XEFG_SMOOTH_LEAD`, `LARP_TICK_LATE_US` | off | Level or worse |
| `LARP_SWAPCHAIN_BUFFERS` | the build's | 6: 145 ms worst frame. Not better |
| `LARP_NO_TEARING` | off | We play with `1`; `0` was not faster |

## Radeon native renderer only

Most can be turned while the game runs: `loop.ps1 laps "A:" "B:LARP_PC_SORT=0"`.

| Switch | If you set nothing | What we found |
|---|---|---|
| `LARP_PC_SORT` * | off | `64`: 0.55 fps |
| `LARP_PC_RUNS` * (needs `LARP_PC_RUNS_FILE`) | on | Joined draws: 31.1 without in the same session where all else was equal; 0.3 to 0.5 fps on average |
| `LARP_PC_UPSCALE_BESIDE` | off | FSR on a queue of its own, beside the first draws of the next frame: 33.6 to 34.3 fps, 1% low 28.1 to 29.0, card 182 to 187 W (29 December). [How](../my-way/GPU-FRAME.md) |
| `LARP_PC_SHADOWS_BESIDE` | off | Shadow maps beside the first of the lighting: 34.2 to 34.6 fps, 1% low 29.1 to 30.0 (29 December). Rain and indoors not looked at |
| `LARP_PC_ASLEEP` * | off | `2`: programs for reflections with nothing to do are not sent: 0.86 ms less on the card (29 December) |
| `LARP_PC_RAYS_BESIDE`, `LARP_PC_RAYS_SPLIT`, `LARP_PC_RAYS_EARLY`, `LARP_PC_RAYS_AHEAD` * | on | Rays' structures on a queue of their own. `0` if the card is lost |
| `LARP_PC_WAIT_PROGRAMS`, `LARP_PC_WAIT_COPIES`, `LARP_PC_WAIT_ENDS`, `LARP_PC_HOME_SHADING` | the shorter waits | The card waits only for what it must |
| `LARP_PC_KNOWN_BUFFERS`, `LARP_PC_KNOWN_FRAMES`, `LARP_PC_KNOWN_PAGES`, `LARP_PC_KEEP_CELLS` | on | Only new bytes go up |
| `LARP_PC_FINER_MIB`, `LARP_PC_TEXTURE_JOBS_US`, `LARP_PC_TEXTURE_WAIT_MS` * | by card; 50 ms | How much texture work one frame may do. The stutter when the camera starts to move was here |
| `LARP_PC_POOL_AHEAD_MB`, `LARP_PC_TARGETS_AHEAD`, `LARP_PC_BOOKS_LOOK_US`, `LARP_PC_HEAP_AHEAD_MB`, `LARP_PC_TEXTURE_SPARES` | by card | Memory made before it is needed. Less for cards with 8 GB: `LARP_PC_POOL_AHEAD_MB=0` |
| `LARP_PC_BY_CARD` | on | The numbers above follow the card's memory. Only 16 GB is measured |
| `LARP_BESIDE`, `LARP_FG_BESIDE`, `LARP_FG_LAYER`, `LARP_FG_PATCHES`, `LARP_PC_FRAME_HELPERS`, `LARP_PC_READ_BEHIND`, `LARP_PC_BACK_STREAMED` | off | Level, or up to 1% that did not repeat |

**Leave these alone: they are cures, not speed.** `LARP_PC_RENDER_SWAP` (striped shadows), `LARP_PC_TARGETS_BACK` (coloured blocks on the sea floor), `LARP_PC_WRITES_LAID`, `LARP_PC_HOME_READS` (black and white patches at 4K). `LARP_MESH_RECORDS=1` made near trees disappear. `LARP_JOBS_OWN=1` stops the game; the asynchronous phases of `LARP_SUBRENDER_ASYNC` stop some cards.

Your result contradicts a row? That is what this page is for. Send it with the output of `loop.ps1 report`.
