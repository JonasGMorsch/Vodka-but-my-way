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

**The largest step, and where to begin: the [Radeon native renderer](RADEON-NATIVE.md)** with [our setup](../my-way/OUR-SETUP.md). Everything else in this section is for the usual renderer.

## RX 7000 and 9000 (RDNA 3 and 4)

**Begin with the [Radeon native renderer](RADEON-NATIVE.md)** (`--card rdna3` or `rdna4`) and [our setup](../my-way/OUR-SETUP.md): nobody has reported it from these cards yet, and that is the number we want most. Save first.

*Measured on the RX 7900 XTX* (Ryzen 7 9800X3D, 16 threads, 32 GB, driver 32.0.32031.5009, 31 December 2026, main `47c4f122`, full build with clang, free clock): noise 0.4 fps; native renderer 49.9 fps with 1% low 27.1 against the usual renderer 40.8 / 14.2 on the same build (3 laps a side, our conditions; the clock differed between the sides, the gap is far above the noise). The PengVIn trial there read 49.7 -> 50.1 fps and 1% low 22.9 -> 26.3: exactly at the noise threshold for fps, favourable in the lows, not proven yet — the day/night pictures by the person at that PC and a ten-minute drive are still to come before it can be `in use` ([the report](https://github.com/JonasGMorsch/Vodka-but-my-way/issues/5)). The step-6 programs alone cost about 0.4 fps there (50.1 with them, 50.5 without, at the 0.4 noise; processor time identical). Most of the register work is **off** by default for you, because these cards have more registers and other rules. The way to find out what your card needs is there: [how to count registers offline](../development/shader-register-pressure.md), on your PC, with your driver, without starting the game. This is where one owner with patience can help everybody who has the same card.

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
