# The processor: what we tried, what helped, what did not

This page is for people and agents who want to make a frame cheaper or shorter on the processor side.
It holds the research notes. The method for finding a wait is in [WAIT-CHAIN.md](../improvement-loop/WAIT-CHAIN.md),
the commands are in [AGENT-GUIDE.md](../improvement-loop/AGENT-GUIDE.md), all switches in
[SWITCHES.md](../improvement-loop/SWITCHES.md). They are not repeated here.

**How to read the numbers**

- All dates are 2026. All numbers come from one PC: Xeon E5-2696 v3 (Haswell, 18 cores, 36 threads), 64 GB DDR4-2133,
  Radeon RX 6800 16 GB, Windows. Other PCs will differ. Where testers measured something, it says so.
- "fps" means real frames of the game, without generated pictures, if not said otherwise.
- "1% low" is the speed of the slowest 1% of frames.
- "CPU ms" is processor time of all threads together for one frame. It is much larger than the frame time, because many
  threads work at once.
- "usual renderer": the one that translates the console's drawing commands. "Radeon native renderer": `LARP_DIRECT=1`,
  `crates/hustler-pc`. Older notes call it "direct drawing".
- From 24 Dec 17:22 on, tests ran with the processor held at 2.30 GHz. Older numbers have a moving clock.
- V4 to V8 in old notes are names of private stages of this work, not releases.
- Scripts named here are in [`tools/measure/`](../../tools/measure) or [`tools/frame/`](../../tools/frame),
  see [the list](../../tools/INDEX.md). Many were written for one PC: set the paths before you use them.

## 1. First question: does the processor limit you at all?

| Case | Who is late | Date |
|---|---|---|
| 4K output, 1080p inside, Radeon native renderer: frame 31.7 ms, of it 26.6 ms waiting for the card, 2.9 ms work of the main path, about 2 ms screen and timer | the card | 29 Dec |
| 720p, usual renderer | mostly the processor | 24 Dec |

If the card is late, less CPU work gives less power use and fewer long frames, but **no more fps**. Judge such a change by CPU ms
and by the 1% low, not by the average.

What one frame costs the processor:

| Part | 4K, native renderer, 29 Dec |
|---|---|
| the game's own code | 184 ms |
| our renderer | 48 ms (35 of it recording draws) |
| Windows | 42 ms |
| graphics driver and Direct3D | 21 ms |
| sound (see [SOUND.md](SOUND.md)) | 14 ms |
| our rewrites of the game's code | 10 ms |
| XeSS | 3 ms |
| everything else | 32 ms |
| **all** | **354 ms** |

For comparison, 24 Dec at 720p with the usual renderer: 554 ms, of it about 240 the game's code and 197 ours (108 for translating draws).

The game's own code is **flat**: 12,199 functions were seen; the first 20 hold 15% of the time, the first 200 hold 45% (26 Dec).
There is no single hot spot to remove, and no endless waiting loop. It also waits for memory: 0.64 to 0.73 instructions a clock and
about 6 misses of the last cache per 1,000 instructions (23 and 27 Dec). One read from RAM took 113 ns alone, 127 ns with 17 busy
threads, 178 ns with 35. So "touch less memory" beats "do less arithmetic" here.

## 2. Shorten the chain, not the sum

A frame is a chain: thread A waits for B, B waits for C. Only work **on the chain** makes the frame shorter.

- **Good example, translation on its own threads.** The drawing lists of the usual renderer are written down first and translated by other
  threads (`LARP_DEFER_LISTS`, on by default, `crates/larp-gpu/src/list/thin.rs`). 7 Dec, heavy place, 720p: 15.5 to 36.6 fps, slowest 1% of
  frames 92 to 42 ms. That is three changes together, not this one alone. On 24 Dec, switched off alone: 24.7 against 35.4 fps.
- **Counter-example, helpers nobody needed.** 27 Dec: three helper threads for the frame's data (`LARP_PC_FRAME_HELPERS`) cut that work from
  3.7 to 1.55 ms. The fps did not move: nobody was waiting for it.

Before you build: `list_play.py` plays a frame again on paper with measured times and changed order. It predicted 32.90 fps where 32.86
were measured, then showed that handing lists over in another order would give at most 0.15 fps (27 Dec). So it was not built. Its rows
about "shorter preparation" are not modelled right; do not trust them. It needs a file of single frames (`LARP_PC_RENDER_LISTS=1`).

`job_path.py` reads the job record (`LARP_JOB_LOG`) and shows which jobs lie on the chain.

## 3. Making the largest jobs parallel

| What | Switch, file | Result |
|---|---|---|
| translate lists on own threads | `LARP_DEFER_LISTS` (`list/thin.rs`) | see above |
| how many of them | `LARP_THIN_THREADS` | 4: 31.7 fps, busiest thread 91%. 6: 35.4 fps (24 Dec). 12 against 8: 1% low 25.3 and 26.4 against 23.5, average the same, CPU 514 against 496 ms (25 Dec) |
| cut a long list in pieces of 40 steps | `LARP_LIST_SPLIT` (`list/thin/split.rs`) | 36.7 to 37.5 fps, frames slower than 30 fps 17 to 10.8% (24 Dec) |
| prepare the descriptor pass early | `LARP_HEAP_PASS_AHEAD=2` (`draw.rs`) | typical wait 5.0 to 1.3 ms (25 Dec) |
| recording threads | `LARP_SUBRENDER_WORKERS` (`apps/larp/src/subrender.rs`) | 6 to 8 are good. More than 8 is impossible: the code keeps them in one byte |
| hand work to the card from an own thread | `LARP_SUBMIT_AHEAD` | on by default |
| copies made early | `LARP_EARLY_COPIES` (`host/early_copies.rs`) | frames with more than 5 ms of copying: 37 and 41 down to 6. Frames over 40 ms did not get fewer |

Traps we met:

- **More threads can be slower.** The first version (7 Dec) translated the same work in 107 ms with 4 threads and in 710 ms with 32:
  the threads fought for one lock. The cure was one lock per thread and taking it for each draw, not for a whole piece. Waiting fell from 28 to
  about 6.5 ms a frame. Best count: 8.
- **Few cores suffer.** A tester with a Ryzen 7 5700G and an RTX 3060 got 20 to 25% *less* fps with translation threads. Others
  gained 12 to 24%, some with less even frames. On 16 threads or fewer, test `LARP_DEFER_LISTS=0` first.
- Splitting recording into 5 recorders plus extra threads was slower: 33.9 against 36.1 fps, and 29.4 against 35.5 with the native renderer.

## 4. Locks and shared memory words

A lock that is free costs little. A lock that is *shared* costs a trip of the cache line between cores, even when nobody waits.

| Change | Switch, file | Result |
|---|---|---|
| look 30 us for a lock before sleeping | `LARP_LOCK_SPIN_US` (30, at most 200; `crates/larp-core/src/sync.rs`) | 35.3 to 35.9 fps, CPU 542 to 537 ms (25 Dec, 3 drives each). Before: 177 sleeps a frame at 163 places, half of them shorter than 17 us |
| three lock changes in textures and tables | `LARP_GLOBAL_TABLES_APART`, `LARP_MIPS_LAND_APART`, `LARP_MIPS_SPIN_US` | +0.4 fps, CPU -8 ms (6 drives each). Sleeps at the first place 96.5 to 51.6 a frame, at the second 17.1 to 6.5 |
| frame memory given out in blocks per thread | `LARP_FRAME_BLOCKS` (16 KB; in `small_cuts.rs`) | one piece 1,257 to 1,529 ns down to 23 to 30 ns with 12 threads; 3.99 to 0.99 ms a frame (26 Dec) |
| shared counters that nobody needs | `LARP_FORGET_QUIET` | 97 to 9 ns each |
| one queue per shard for heap copies | `LARP_FEED_SHARDS` (32) | part of the 7 Dec work |

How to find such a place: `xperf_contention.py` and `xperf_waits.py` for sleeps; for shared words look for a locked instruction with far
too many samples (`xperf_hot.py`, `hot_code.py`). A test with 12 threads off the game shows it at once; a test with one thread does not.

## 5. Wake-ups and the game's job workers

The game starts 13 job workers here (8 + 5). A frame has about 5,500 small jobs; from one job to the next takes 0.23 us. The main thread
runs 1.35 ms of a 29.4 ms frame and sleeps the rest, in about 16 waits (27 Dec). A thread that is woken runs after 7 us in the typical case and
after 18 us in the worst 1%. No ready thread waits for a free core on this PC. About 95 hand-overs a frame cost 0.64 ms together.

So we tried hard to wake the workers better. **Nothing here was worth keeping on:**

| Idea | Switch (off by default) | Result |
|---|---|---|
| workers look for work before sleeping | `LARP_JOB_LOOK_US` | 1 ms of looking: +24 ms CPU, no fps |
| another worker for less work | `LARP_JOB_SHARE` (16 is the game's way) | 4: 34.7 against 35.3 fps |
| no worker sleeps while a job lies in line | `LARP_JOB_SPREAD` | about 1 fps in two drives, the gaps in the trace unchanged: not proven |
| our own hand-out of jobs | `LARP_JOBS_OWN` | main thread waits 17.5 ms whatever we did; 2 of 5 drives stopped with an error |
| jobs in another order | `LARP_JOB_ORDER`, `LARP_JOB_ORDER_WAKE` | no fps |
| wake workers when the main thread waits | `LARP_JOIN_WAKE` (`crates/larp-hle/src/joinwake.rs`) | 35.8 against 36.1 fps |
| 12 or 16 workers of the game's kind | older private build | fps -1 to -3%, CPU +5 to 12%; 12 + 5 workers crashed |

The files are in `apps/larp/src/title_opt/` (`job_*.rs`). The lesson: the waits come from what the jobs wait *for*, not from the waking.

## 6. Hyper-threading, cores, clock

- **Two threads on one core.** Beside a busy neighbour a thread runs at 72% speed; the core does 1.45 times the work. 42% of the game's CPU
  time runs that way (27 Dec, `smt_cost.py`, `twins.py`).
- **Tying the game to one thread per core** was a disaster: 40.7 to 24.6 fps at 1440p (20 Dec). That is *not* the same as
  switching hyper-threading off in the BIOS, because the program still starts threads for 36.
- **Hyper-threading off in the BIOS** (20 Dec, 1440p, two runs each): 43.0 fps with 6 recorders, 42.8 with 8; before about 42.1. Other settings changed between
  the two days, so this is no clean comparison. It did not hurt at 1440p, but at 960p on the same day the processor
  reached 93.5% load. With hyper-threading on again it stayed below 64%. We keep it on.
- **Placing threads by hand** on chosen cores: 34.6, 34.9, 31.4 and 32.6 fps against 36.0 to 36.5 when Windows chooses (24 Dec). Leave it alone.
- **Core parking.** Windows' "Balanced" plan left 4 of 18 cores asleep at 1.2 GHz while the other 14 were full. All cores allowed: 69.15 to 70.74 pictures
  a second (generated ones included), pictures over 40 ms from 83 to 33 (22 Dec, 960p with XeSS frame generation). On a processor with many cores, check it. It is a
  Windows setting for the whole PC: ask the owner first, and note the old value.

  ```powershell
  powercfg /query SCHEME_CURRENT SUB_PROCESSOR CPMINCORES      # read it first
  ```

- **Why the clock is held in tests.** With turbo on, the clock moved between 2.9 and 3.17 GHz *inside one drive*, and one drive fell to 2.2. That is more than most
  of our gains. At a fixed 2.30 GHz the processor takes 87 to 104 W and drives repeat. It costs fps (4K: 30.7 to 29.2), so turbo goes back on for play.
  Windows did not obey a limit of 2.6 GHz here; only "turbo off" worked. How to: README of the improvement loop, "A fixed clock".
- **Priority is inherited.** A game started from a script that itself runs at low priority on two cores gets the same: it ran at 7 fps
  (27 Dec). Start the game from a normal window.

## 7. Rewriting hot spots of the game's code

Files: [`apps/larp/src/title_opt/`](../../apps/larp/src/title_opt). Each rewrite checks the bytes of the game first and stays out if they are different, so
another version of the game runs its own code.

`LARP_TITLE_CUTS` holds the small ones as bits. All are on by default; `0` turns all off; a hex number picks some. The list of bits is at the top of
`small_cuts.rs`. Examples:

| Bit | What | Off the game, per call |
|---|---|---|
| 0x1 | frame memory: no divisions, first read takes the line | see section 4 |
| 0x400 | which cells a light reaches, 7 points at once | 67 to 33 ns |
| 0x800 | points in triangles (16 points, 24 triangles) | 197 to 42 ns |
| 0x1000 | skin bones, 8 at once | 13 to 9 ns posed, 40 to 45 down to 25 ns not posed |
| 0x2000 | joining two lists (80 entries) | 1,390 to 650 ns |
| 0x4000 | walk through a hash table | 2.5 to 4 times as fast |
| 0x10000 | sound filters | see [SOUND.md](SOUND.md) |
| 0x80000 | spheres | 4.1 to 1.95 ns when none is near; 4.5 to 4.3 in the worst case |
| 0x100000 | emptying a table (8,192 chains) | 7,100 to 1,900 ns |

In the game: the first ten together took the game's own code from 241.0 to 230.4 ms a frame. All on against all off, 24 Dec: 35.3 against 34.3 fps.

### How to do one

1. **Find it** with a trace: function, share of time, and *who calls it*. Look at the caller first. Often the call is not needed at all.
2. **Write the new one** beside the old one, with a test that calls both with the same input. Compare every byte of the result. The tests map the
   game's own image without starting it:

   ```sh
   LARP_TITLE_IMAGE=<path of the game's image> CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
     cargo test --release -p larp small_cuts -- --nocapture
   ```

   Look at `title_cuts_do_what_the_titles_code_does`, `skins_are_the_same`, `lights_reach_the_same_cells` for the form, and at
   `title_cuts_cost`, `filters_cost`, `lookups_cost` for the ns.
3. **Use real calls.** With made-up calls, five functions taken from another open project (larp-more-better) looked 17 to 38% faster. With 20,000 recorded real calls
   each, **one** was faster (314 to 177 ns, kept as `borrowed.rs`) and four were *slower* (for example 43.9 to 45.0 ns). The recorder is not in this tree any more; `borrowed.rs`
   says in which commit it was.
4. **Then one traced drive**: did *this function* get cheaper? Two equal drives differ by up to 10 ms of CPU, so the total cannot prove a gain below 2%.
5. **Check that the switch arrived.** Three of our sessions compared a thing with itself. Read the start of the log: it says which cuts are in place.

For our own code there are the same kind of benches:

| Script | What it measures |
|---|---|
| `bindbench.sh` | the usual renderer's tables, made-up but fixed input (4,000 tables), ns per table and a checksum of all words written. Same checksum = same result. It said about 1 ms a frame; the trace then gave 1.1 to 1.6 |
| `bindpair.sh` | two builds in turns, because one bench drifts by about 3% between runs |
| `recbench.sh` | the native renderer's recorder, ns per dispatch: 1,690 to about 1,215 |

Results for our own code: a view that is known already 65 to 17 ns (7.26 to 5.60 ms a frame), reads of tables 103 to 58 ns, placing constants 805 to 576 ns.

### Rules learned from slow "fast" code

- Hints to load memory early (prefetch) inside loops cost 1.1 to 1.6 ms a frame *more* than they saved. Removed.
- In Rust, closures and mapping over arrays kept wide values in memory instead of registers: 2 to 5 times slower. Use macros and plain `let`.
- Writing small and reading back large from the same place makes the processor wait ("store forwarding"). Bit 0x8 is only that.
- A locked write for a mark that is set already is wasted: read first (bits 0x2, 0x4, 0x80).
- Bit 0x200000 (skip empty mesh draws) made things near trees disappear. It stays off without `LARP_MESH_RECORDS`.

## 8. Console instructions on older processors

The console's processor is a Zen 2. Older PC processors do not have some of its instructions. Each use then stops the thread with an error, which our handler answers.
That is very slow.

| Instruction | What we do now | Switch |
|---|---|---|
| `clzero` (empties a cache line) | the loop is replaced by plain stores | `LARP_PATCH_CLZERO` |
| `monitorx`, `mwaitx` (wait for a memory word) | replaced in place by a harmless pause | `LARP_PATCH_WAITS` |
| `extrq`, `insertq` (bit fields) | a short call to code with common instructions | `LARP_PATCH_INSERTQ` |

Code: `crates/larp-loader/src/console_insn.rs`, `insertq_thunk.rs`. A place is changed **when it fails for the first time**, never by searching the code for
bytes that look right. On a Zen processor nothing of this runs.

Before (7 Dec, older build): one recording thread spent 39% of its time in the error handling. After: none. `clzero` alone came to about 25,000 errors a second.
**Rule: replace the instruction, do not imitate it each time.**

Check on your PC: any time in `crash::handler` in a trace means a place we do not know yet. Please report it with the processor's name.

## 9. The graphics driver's own threads

- `LARP_DRIVER_THREADS` exists **only** in Vodka Continued's native renderer (`native/crates/larp-gpu/src/driverthreads.rs`). Do not expect it to act on the others.
  It ties the driver's threads to chosen cores. In another fork, that tie made 47 frames over 50 ms; with `0` there were none, and switched on again 33.
- `LARP_DRIVER_CORES` (`driver_threads.rs`, off) is our version for the others. Radeon, 28 Dec, 2 laps each: 35.8 against 35.7 fps, frames over 50 ms 21 against 17. The Radeon driver's threads use
  almost no time. NVIDIA: not measured by us.
- **Never list all threads of the PC inside the game.** The Windows call for it (Toolhelp) took 60 ms with 6,400 threads on the PC; asking only our own process takes less than 0.1 ms
  (`crates/larp-core/src/own_threads.rs`). A tool that does it once a second gives you one bad frame a second. The mod that flies our test route does (27 ms).

## 10. Stutters and freezes we found

| What you see | Cause | Cure | Result |
|---|---|---|---|
| first camera move after loading | a lock slept about 340 times; shadow targets made while recording; 300 to 420 MiB of new memory in half a second | look before sleeping (`LARP_PC_BOOKS_LOOK_US`), make targets ahead (`LARP_PC_TARGETS_AHEAD`), limits on new memory (`LARP_PC_NEW_MIB`, `LARP_PC_FINER_MIB`) | worst frame of the first 2 s from 69 to 120 down to 41 to 46 ms; 0.1% low 10.8 to 20.2; average the same (26 Dec, 9 laps, night, 1440p) |
| hitch when many textures arrive | all of them handled in one frame | at most 3 ms a frame (`LARP_PC_TEXTURE_JOBS_US`) | part of the above |
| a freeze of about 350 ms while driving | a new 128 MB upload heap was made: 334 ms in one Windows call | heaps made in the menu (`LARP_UPLOAD_READY_MB`) | freezes in 0 of 7 drives against 2 of 9 |
| hitch at a change of scene | ray structures built 4 at a time | 16 at a time | 1% low 17.9 to 22.5, frames over 50 ms 8.5 to 2.5 (28 Dec) |
| 3 to 16 slow seconds, at random | Windows moves memory pages about, mostly when free RAM runs out (once with 12 GB free: not fully explained) | keep RAM free, see [MEMORY.md](MEMORY.md) | 29 to 32 against 33 to 36 fps; seen in 10 of 24 drives |
| picture stands for about 1 s, once a minute | **our own bug**: the fix for the save page took each autosave for the pause menu's page | only that page, only right after the pause menu (`LARP_SAVE_PAGE_STILL`, `title_opt/save_page.rs`) | cured 29 Dec |
| freezes of 300 to 520 ms | **our own work beside the game**: an offline shader compiler | nothing heavy beside a game | 28 Dec |
| hitch at loading the world | about 650 to 670 ms in one frame | open | still there |

Two rules came out of this:

- **Test at least 3 minutes, over an autosave.** Our laps took 60 to 90 seconds and never saw the autosave freeze. The player saw it at once.
- **Suspect yourself first.** Before you blame the build, ask what else ran on the PC.

## 11. What failed (do not repeat without a new reason)

| Idea | Result |
|---|---|
| second thread helps at submission (`LARP_THIN_SUBMIT_HELP`) | no gain |
| lists cut in pieces of 24 instead of 40; 10 translators | no gain |
| texture clean-up on an own thread (`LARP_MIPS_LATER`) | no gain, off |
| `LARP_HEAP_HELD_SET` | no gain, off |
| cache for short-lived tables | only 4.3% were found again |
| fewer, larger lists (`LARP_CARRIERS`) | 214 lists to 71, CPU -1%, but 35.4 against 36.0 fps |
| showing the picture from another thread (a branch, not in this tree) | the wait fell from 13 to 15 down to 0.1 ms, fps the same: the wait moved |
| frame generation off at 720p to save time | 33.5 against 35.6 fps |

"No gain" here means: on this PC, on that day. An idea with a good reason behind it is closed only when a trace shows that its own part does not work.

## 12. The whole way, once

1440p, usual renderer, 27 Dec. The first row is the official 1.1.3 source **built by us, without PGO and for any processor**. The official download is
made with PGO (see [BUILD.md](BUILD.md)) and may be faster, so part of the difference can come from the building.

| Build | fps | 1% low | CPU ms |
|---|---|---|---|
| 1.1.3 | 28.7 | 14.7 | 615 |
| this work, same settings | 36.4 | 16.8 | 480 |
| this work, with our settings | 37.8 | 26.2 | 470 |

## 13. Open ideas

These are **estimates or guesses, not measured**.

- Six and eight cores: which of the thread switches should be off by default. We have only two testers' numbers. This is the most useful thing a stranger can bring.
- World loading: the frame of about 650 ms has three known parts (making memory about 100 ms, mapping it about 115 ms, buffers about 130 ms). Making the memory in the menu
  could take a third away.
- The game's code waits for RAM. Packing data that is read together (as in bits 0x100 and 0x2000) should give more than faster arithmetic. No list of candidates exists yet.
- A hybrid processor (fast and slow cores): never tried. Which threads may sit on slow cores is unknown.
- AMD processors with the large cache: never tried. Since the game waits for memory, the gain could be large.

When you measure one of these, write down processor, card, driver, resolution, clock, route, number of laps, and the commit, also when it failed.
