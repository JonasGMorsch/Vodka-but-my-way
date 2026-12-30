# Which switches for which PC

All of these are environment variables, read when the game starts. `loop.ps1` tries them for you; to try one by hand, use `.\scripts\improve\loop.ps1 ab "A:" "B:LARP_THIN_THREADS=12"`.

The long list, with what we found for each, is [SWITCHES.md](SWITCHES.md).

**Everything here was measured on one PC:** Xeon E5-2696 v3 (18 cores, 36 threads, held at 2.3 GHz on purpose, turbo off), RX 6800 16 GB, 64 GB DDR4-2133, Windows 11. Where it says *not measured*, it is a reason to try, not a promise. Please send your numbers.

## First: what is your limit?

Play in a busy street with frame generation off and look at the performance panel (F10), or at the table `loop.ps1` prints.

| You see | Your limit | Start with |
|---|---|---|
| card at 95% and more | the graphics card | `-Group card`, lower internal resolution |
| card well under 90%, one thread near 100% | one processor thread | `-Group cpu` |
| card well under 90%, all threads busy | too few cores | `-Group cpu`, fewer threads for the game's helpers |
| fine on average, but it hitches | waiting: files, memory, shaders | `-Group stutter` |
| Windows is short of memory, the disk is always busy | RAM | `-Group ram` |

A card that waits looks like a weak card in the fps counter. That is why the loop shows processor time per frame: if it falls and the fps do not, the card is the limit now.

## GTX and other cards without hardware for rays

You use the **usual (translating) renderer**, as before, and this branch is for you as well. Most of its first hundred commits are about it: less work for each draw, each table and each upload, C parts built with clang, and native code in place of console instructions your processor cannot run. It needs **no** shader pack and no setup. On our PC, at 2560x1440, this renderer took 470 ms of processor time a frame where our build of the unchanged 1.1.3 source took 615, and its 1% low was 26.2 instead of 14.7 fps. At 4K output with XeSS 2x it ran at 32.6 real fps against 22.5 of the official release. *Not measured on any GeForce.* Yours will be the first numbers.

Try, in this order: `-Group cpu`, then `-Group stutter`. **With 16 threads and fewer begin with `LARP_DEFER_LISTS=0`:** a tester with a Ryzen 7 5700G and an RTX 3060 had 20 to 25% less fps with our default, in an earlier version.

## NVIDIA RTX

DLSS and Reflex are untouched. The native renderer has six small fixes ([MAP](MAP.md)), five of them for every card: please tell us if anything looks different. The changes in the usual renderer apply to you too. The Radeon native renderer is not for you: use the one in `native/`. *Not measured on any RTX card.*

**A long frame every few seconds?** NVIDIA's driver compiles shaders again in the background while you play. Look with `loop.ps1 trace -Frame 1` what the long frames wait for, and at the thread table for *D3D Background Thread*. Leave `LARP_DRIVER_THREADS` and `LARP_DRIVER_CORES` alone at first: holding those threads on one core gave players of Tequila such frames (its reports 116 and 197).

## RX 6000 (RDNA 2)

On by default, nothing to do: FSR 3.1 instead of the newer one (0.94 against 2.24 ms at 1440p), the register work for compute shaders, and compute shaders with more lanes at once where that was faster. For XeSS frame generation add `LARP_XEFG_QUEUE=own`: 2.0 instead of 3.7 ms of the card per real frame. It works with `libxess_fg` 1.3.1.78; with any other version it falls back by itself.

For the largest step, the [Radeon native renderer](RADEON-NATIVE.md).

## RX 7000 and 9000 (RDNA 3 and 4)

**One RX 7900 XTX report** (30 December 2026; usual renderer; Ryzen 7 9800X3D with 16 threads, 32 GB, driver 26.12.1): 3840x2160, FSR 4.1 Quality + XeSS 2x, night lap, noise 0.1 fps. Baseline 34.6 fps, 1% low 29.1, 220 to 226 ms of processor time a frame; the card's drawing queue 93 to 94% busy.

- **Kept:** `LARP_DEFER_LISTS=0` (34.6 to 34.8 fps, 1% low 29.1 to 29.3, 225.7 to 215.5 ms of processor time) and `LARP_TILE_QUEUE=1` (34.8 to 35.4 fps, 1% low 28.9 to 29.3, 225.3 to 220.5 ms). Together **35.4 fps, 1% low 30.8**, 215.2 ms (3 laps each; pictures not compared yet).
- **Small, on stutter:** `LARP_RT_SLAB_HEAPS=0` (1% low 27.8 to 29.5, 0.1% low 19.3 to 24.6, longest frame 59 to 42 ms, frames over 50 ms 1.0 to 0.3).
- **No change:** `LARP_SUBRENDER_WORKERS=6` and `7`, `LARP_ASYNC_COMPUTE=0`, `LARP_DESCRIPTOR_SINGLE_PASS=1 LARP_OPT_VIEW_MIRROR=1`.
- **Worse:** `LARP_THIN_THREADS=4` (1% low 30.2 to 28.4, frames over 50 ms 0.0 to 0.7), `LARP_THIN_SPIN_US=100`, `LARP_INFLATE_CACHE_MB=2048` (1% low 29.2 to 23.6, longest frame 44 to 129 ms), `LARP_JOB_SPREAD=30`. `LARP_SEND_AS_PREPARED_PARTS=4 LARP_SEND_AS_PREPARED_MIN_WEIGHT=64` was kept only by RAM (13.9 to 12.5 GB), its frame figures were flat or slightly worse.

Tables in [RESULTS.md](../my-way/RESULTS.md).

*RX 9000, and most of the rest on RX 7000, still not measured.* Most of the register work is **off** by default for you, because these cards have more registers and other rules. The way to find out what your card needs is there: [how to count registers offline](../development/shader-register-pressure.md), on your PC, with your driver, without starting the game. This is where one owner with patience can help everybody who has the same card.

## Intel Arc

*Not measured.* The usual renderer. XeSS is where you would expect it.

## Few cores (4 to 8)

Our PC has 36 slow threads, yours few fast ones, so some of our settings may be **wrong for you**. Start with `LARP_THIN_THREADS=4`, `LARP_SUBRENDER_WORKERS=6`, and `LARP_SEND_AS_PREPARED_PARTS=2` against the defaults. Leave `LARP_THIN_THREADS=12` alone.

## 16 GB of RAM

`LARP_INFLATE_CACHE_MB=256`, no `LARP_LARGE_HEAP_MB`, and `LARP_DSTORAGE_STORE_ZLIB=1` if you have 20 GB free on an SSD: unpacked data then lies on the disk, not in memory. *Not measured on such a PC.* The panel leaves out memory in large pages; the loop's table counts it. With the set below the usual renderer uses some 4 GB *more* than the release, so do not copy it to such a PC. For the Radeon native renderer take `LARP_LARGE_HEAP_MB=1024` in it: 15 GB in all, against 17 of the release.

## The set we play with

On the PC above. It is a place to start, not the best for yours.

```text
LARP_THIN_THREADS=12  LARP_DESCRIPTOR_SINGLE_PASS=1  LARP_OPT_VIEW_MIRROR=1  LARP_THIN_SPIN_US=100
LARP_SEND_AS_PREPARED_PARTS=6  LARP_SEND_AS_PREPARED_MIN_WEIGHT=64  LARP_TILE_QUEUE=1  LARP_RT_SLAB_HEAPS=0  LARP_CARRIERS=1
LARP_INFLATE_CACHE_MB=2048  LARP_LARGE_HEAP_MB=6144  LARP_DSTORAGE_STORE_ZLIB=1  LARP_DSTORAGE_ZLIB_CAP_MB=20480
LARP_XEFG_QUEUE=own  LARP_XEFG_PRESENT_THREAD=1  LARP_XEFG_SMOOTH_MS=12
```

All of it together was worth 1.4 fps and nearly all of the gain in the 1% low (16.8 without, 26.2 with). The last line is what makes generated pictures come at an even beat: 95% of them where they belong, against 73%.
