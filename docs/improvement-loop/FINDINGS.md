# What helped, what did not, and how we know

One PC: Xeon E5-2696 v3 (18 cores, 36 threads, **held at 2.3 GHz on purpose:** the turbo is off, so that [no power window blurs the runs](README.md#a-fixed-clock-read-this) and slow code stands out in the laps and in traces), RX 6800 16 GB (driver 32.0.21045.35002), 64 GB DDR4-2133, Windows 11. **No other card or processor was measured.** "Card" is the graphics card's time for a frame, "processor" the time of all the game's threads together for a frame. fps are the game's own frames, without generated pictures.

## The whole, against the official release

The 1.1.3 release program as downloaded with its own settings, against this branch with the Radeon native renderer and our settings. `fast-drive` by day, 1920x1088 to 3840x2160, XeSS 2x on both sides, warm caches, three starts each, taking turns.

| | official 1.1.3 | this branch, usual renderer | this branch, Radeon native renderer |
|---|---|---|---|
| real fps | 22.5 | **32.6** | **34.4** |
| 1% low | 13.3 | 26.5 | **28.9** |
| 0.1% low | 10.9 | 21.2 | **26.1** |
| longest frame, mean (worst) | 94.5 (117.0) ms | 52.8 (80.0) ms | **38.3 (38.7) ms** |
| frames over 50 ms, three laps together | 326 | 1 | **0** |
| processor a frame | 591 ms | 468 ms | **365 ms** |
| processor / card power | 91 / 151 W | 96 / 159 W | 92 / 169 W |
| RAM the start adds on the PC | 17.2 GB | 20.7 GB | 19.6 GB; **15.0** with a smaller block |

**The older renderer uses more RAM than the release, the Radeon native one can use less.** The panel shows 13.9 GB for the official release and 8.6 for the Radeon native renderer, and that is misleading: like Task Manager's list of programs it leaves out memory in large pages. We locked 6 GB of those (`LARP_LARGE_HEAP_MB=6144`, off unless you set it). So the table counts what the whole PC has less, good to about half a GB. Looking closer paid off:

- **The Radeon native renderer needs 1 GB of them, not 6.** It ever wrote 685 MB. With 1 GB: 15.0 GB in all in place of 19.9, 34.5 against 34.4 fps, processor 372 against 382 ms a frame (two laps each). With none: 14.5 GB, 34.3 fps, 384 ms (two laps). We had tested the switch with the usual renderer and carried it over unseen.
- **Unpacked files in RAM (usual renderer): 2 GB by default, not 12.** An earlier state of this branch took 12 GB when a PC has 48 GB or more. 2 GB: 20.4 GB in all in place of 26.2, both 35.5 fps, 1% low 17.5 and 18.1 (2560x1440 by day, no other switches, two laps each). Below 48 GB it is what the release has. With unpacked files kept on the SSD as well, frames over 50 ms fell from 7.3 to 3.0 a drive, because Windows no longer moved memory about in play.
- **What is left:** the usual renderer without any switches still takes about 4 GB more than the release on a PC with 64 GB. Memory kept ready for uploads, things kept a few seconds longer, and the game's heaps in large pages, which are taken whole, are the likely ones (`loop.ps1 improve -Group ram`).

The card uses *more* power because it waits less. The official one keeps its native renderer closed on RX 6000, so it draws with the usual one: the first two columns compare like with like, as far as the renderer goes. The middle column was flown ten hours after the others, three laps in a row; the Radeon native renderer, flown again beside it, gave 34.4 fps once more.

**The usual renderer at a smaller picture,** where the processor is the limit: 2560x1440, by night, no frame generation.

| | fps | 1% low | 0.1% low | processor |
|---|---|---|---|---|
| 1.1.3, built by us from its unchanged source, its own settings | 28.7 | 14.7 | 11.1 | 615 ms |
| this branch, without our settings | 36.4 | 16.8 | 12.6 | 480 ms |
| this branch, our settings | 37.8 | 26.2 | 21.5 | 470 ms |

(Three laps, two for the middle row. An earlier state of this branch, on the same 1.1.3.)

## What helped, one by one

Each against the state before it, mostly two to four laps a side. **They do not add up:** other days, other resolutions, other states of the code.

| Change | Why it helps | Measured |
|---|---|---|
| Only new bytes of a frame's data go to the card | one writable view of the whole block made all of it look changed; 17 to 5.2 MB a frame | 36.9 to 37.8 fps, processor 406 to 387 ms. Part of it was a cost of our own |
| Only new bytes of buffers that are written again | 18.7 of 23.5 MiB a frame were there already | 37.7 to 38.2 fps, 1% low 26.6 to 27.7 |
| XeSS frame generation on a compute queue of its own | its dispatches no longer stand in line with the drawing | card 3.7 to 2.0 ms a real frame, 30.3 to 32.4 fps; at 1440p by night 3.1 fps |
| Structures for rays on a compute queue; the drawing waits at its first rays only | the drawing queue stood still 1.3 to 1.5 ms a frame, now 0.6 | 32.0 to 32.9 fps for the later wait and split lists |
| Neighbouring mesh draws in one call | each costs this card some 600 ns before it draws anything, and there are about 6,400 | 0.3 fps, card 28.9 to 28.5 ms |
| Draws sorted by pipeline where order cannot show | fewer changes between those calls | 32.9 to 33.5 fps, twice |
| Memory made ready before the camera moves | 300 to 420 MiB in half a second, one mapping after another, with the drawing waiting | longest frame at the start of a drive 69-120 to 41-46 ms, 0.1% low 10.8 to 20.2 |
| Fewer calls that map memory | an address keeps the memory it had | drawing queue held 270 to 84 ms in 13 s; same average |
| Hot spots of the game's own code rewritten | the same results to the bit, with wider instructions | processor 554 to 528 ms for the first ten |
| Sound | reused XMA frames, cheaper reverb tails, two filters at 902 to 442 and 533 to 267 ns a call, Opus with clang 10% | part of the row above; no fps by themselves |
| C parts built with clang | see [the agent guide](AGENT-GUIDE.md#the-compiler-check-this-before-you-measure-anything) | 1,529 to 1,511 million cycles a frame; no fps |
| Console instructions run natively | an Intel processor without them stops at each one and has to be helped over it | needed there, nothing on processors that have them |
| FSR 3.1 instead of the newest on RDNA 2 | | 0.94 against 2.24 ms at 1440p |
| Even beat for generated pictures | shown from a thread of its own, held a little | 95% of them in their place against 73% |

**Shader registers.** Translated for a PC, 52 of the 2,682 compute programs did not fit into the registers of an RX 6800 and moved values to memory: 87.7 KB together. With the changes here it is 9 programs and 2.4 KB, and none of those is in the frames we measured. **On the route above this gives no measurable fps:** the official program with our shader files ran 28.5 fps against 28.7. We keep it because heavy scenes with rays use other programs, and because the way to count is worth having for RDNA 3: [shader-register-pressure.md](../development/shader-register-pressure.md).

## What did not help

So that nobody has to try it blind. All on the RX 6800.

- **The game's own async compute beside eight recording threads:** 1.0 to 1.4 fps slower. Work was ready for 20 ms and then stood in line behind one 6.2 ms piece of frame generation. This card works on four compute queues at once, but on no more than two normal ones beside one of high priority. Each kind of work by itself, with normal priority (32 laps in two starts):

  | Kind of work (`engine/beside.rs`) | fps against none | Drawing queue |
  |---|---|---|
  | 0, 1 (both in the set called `good`) | -0.7 each | 0.2 ms less work, 0.8 ms more waiting |
  | 2 | -0.8 | nothing saved, 0.8 ms more waiting |
  | 9 | -1.9 | 1.3 ms less work, 3.0 ms more waiting |
  | 3, 6, 10, 15 | 0 to -0.3 | within the scatter |
  | 11, 12, 14 | +0.2 to +0.3 each | together in the second start -0.2: nothing left |

  So the set chosen on NVIDIA is not good on an RX 6800. Other Radeons: not tested.
- One shared picture instead of two for XeSS frame generation; showing pictures from a compute queue: nothing.
- Fewer shader registers for their own sake: 3 of 26 programs got faster.
- Exact float maths in all compute shaders: 1.7 ms a frame dearer.
- Task shaders, and `ExecuteIndirect` calls that set root arguments: **hung this driver every time.**
- Prefetching a table's entries ahead: no gain in the trace.

## Where the gains were: the wait chain

Lists of slow functions gave us little. This gave most of the table above: take one long frame, or one pause of the card. Ask what it waited for, then what *that* waited for, until the end. Several times the end was a wait we had put there ourselves. [How to do it, step by step](WAIT-CHAIN.md).

## Not tested

RX 7000, RX 9000, any NVIDIA or Intel card, processors with few cores, PCs with 16 or 32 GB, Linux, HDR, long play with the Radeon native renderer.
