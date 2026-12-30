# Results: before and after

All on **one PC**: Radeon RX 6800 16 GB, Xeon E5-2696 v3 (18 cores, 36 threads), 64 GB DDR4-2133, Windows 11, driver 32.0.21045.35002. The processor's turbo is off and its clock held at 2.3 GHz **on purpose, for all sides**, so that small differences can be seen. Expect higher fps on a newer processor, and perhaps a smaller difference. Generated frames are never counted.

## The whole, against the official release

![Real fps, 1% low and 0.1% low of the official 1.1.3 and both renderers here](charts/whole.svg)

*(From 28 December. Later builds are faster; this is renewed after the next full round of runs.)*

VIrage 0.7.3.post1, the `fast-drive` route by day, 1920x1088 to 3840x2160, XeSS 2x, warm caches, three starts each, 28 December.

| | official 1.1.3 | here, usual renderer | here, Radeon native renderer | native against official |
|---|---|---|---|---|
| real fps | 22.5 | 32.6 | **34.4** | +53% |
| 1% low | 13.3 | 26.5 | **28.9** | 2.2 times |
| 0.1% low | 10.9 | 21.2 | **26.1** | 2.4 times |
| longest frame, worst of three laps | 117 ms | 80 ms | **39 ms** | a third |
| frames over 50 ms, three laps | 326 | 1 | **0** | none left |
| processor time a frame | 591 ms | 468 ms | **365 ms** | -38% |
| processor power | 91 W | 96 W | 92 W | the same, for half as many frames again |
| card power | 151 W | 159 W | 169 W | it waits less |
| RAM the start adds on the PC | 17.2 GB | 20.7 GB | 19.6 GB, or **15.0** | see below |

The official release uses its usual renderer here too, because it keeps its own native one closed on RX 6000. So the first two columns compare like with like. **The usual renderer here takes 3 to 4 GB more RAM than the release: a weak spot of ours.** The 15.0 GB are the Radeon native renderer with `LARP_LARGE_HEAP_MB=1024`, measured later, at 34.5 fps. The middle column was flown ten hours after the others.

### RAM, by itself

What the start of the game takes from the whole PC, large pages included. 64 GB PC, to 3840x2160.

| | RAM | |
|---|---|---|
| official 1.1.3 | 17.2 GB | 28 December |
| here, usual renderer | 20.7 GB | 28 December, with 6 GB in large pages |
| here, Radeon native renderer | 19.6 GB | 28 December, with 6 GB in large pages |
| the same, `LARP_LARGE_HEAP_MB=1024` | 15.0 GB | 28 December: as fast |
| builds of 29 December | 13.8 to **14.3 GB** | three laps each; the last with a quick build |

The card's own memory: 12.8 of 16 GB on 29 December.

**For a PC with 16 GB this is close and not enough yet.** Windows needs some GB as well, so part of it goes to the page file. How that plays is **not measured**: our PC has 64 GB, and some stores are larger there than they would be on yours. What to try: [MEMORY.md](MEMORY.md).

## The processor side: for every card

![Processor time a frame at 4K and at 1440p](charts/processor.svg)

Where the processor is the limit, at a smaller picture (2560x1440 by night, no frame generation, usual renderer on both sides). An earlier state of this code:

| | fps | 1% low | 0.1% low | processor time a frame |
|---|---|---|---|---|
| 1.1.3, built by us from its unchanged source | 28.7 | 14.7 | 11.1 | 615 ms |
| here, no settings changed | 36.4 | 16.8 | 12.6 | 480 ms |
| here, with our settings | **37.8** (+32%) | **26.2** (+78%) | **21.5** | **470 ms** (-24%) |

**Read this row with care:** 1.1.3 was built by us, without profile-guided optimization and for any processor. The program you download is made with it and may be faster, so part of the difference can come from the building. The first table is against the real download.

Nothing in this table is made for AMD cards alone, so **we expect it to help on NVIDIA and Intel cards as well. Nobody has measured it there.** The second line shows what you get without touching a switch; the third is why flag tuning is worth an evening: the average moves a little, the bad moments a lot.

## The AMD side: the card, step by step

Each line against the build before it, on the same laps. Six laps, three a side, unless it says otherwise.

| Date | Change | real fps | 1% low | card power |
|---|---|---|---|---|
| 29 Dec | a third of the draw calls (3,301 to 939 in one frame); reflection programs with nothing to do are not sent | 32.5 to 33.6 | 28.1 to 29.0 | 179 to 184 W |
| 29 Dec | FSR runs beside the first draws of the next frame (quick build) | 33.6 to 34.3 | 28.1 to 29.0 | 182 to 187 W |
| 29 Dec | shadow maps drawn beside the first of the lighting (quick build, clock not held) | 34.2 to 34.6 | 29.1 to 30.0 | 186 to 188 W |

These start below the 34.4 above because FSR 4.1 came in between: a finer picture that cost about 2.8 ms more a frame at first, 0.4 ms less since we shortened its programs. Laps of different sessions differ a little, so the lines do not chain exactly.

**The card's power is a measure of its own here.** This card may draw 200 W. At 151 W and "99% busy" it was mostly waiting. Each step that let two things run side by side brought it nearer.

Single changes with their numbers, and **what did not help**: [FINDINGS.md](../improvement-loop/FINDINGS.md). How the last two work: [GPU-FRAME.md](GPU-FRAME.md).

## RX 7900 XTX (RDNA 3), usual renderer

One report, 30 December 2026: RX 7900 XTX 24 GB (driver 26.12.1), Ryzen 7 9800X3D (8 cores, 16 threads), 32 GB RAM, Windows 11. Fork with the Vodka Continued 1.1.4 merge, full LTO build with clang-cl; 3840x2160 output, FSR 4.1 Quality (2560x1440 drawn) + XeSS frame generation 2x, Series X; VIrage `lap-night` (45 s, the densest streets by night); processor clock free, no power sensors. Build switches: `LARP_FSR_VERSION=4.1 LARP_XEFG_QUEUE=own LARP_XEFG_PRESENT_THREAD=1 LARP_XEFG_SMOOTH_MS=12 LARP_NO_TEARING=1 LARP_DSTORAGE_STORE_ZLIB=1 LARP_DSTORAGE_ZLIB_CAP_MB=20480 LARP_DSTORAGE_ZLIB_ROTATE=0`.

| | usual (3 laps) | `LARP_DEFER_LISTS=0` (3 laps) |
|---|---|---|
| real fps | 34.6 | **34.8** |
| 1% low | 29.1 | **29.3** |
| 0.1% low | 25.2 | **25.9** |
| longest frame, worst of three laps | 40 (worst 44) ms | **39 (worst 40) ms** |
| frames over 50 ms | 0 | 0 |
| processor time a frame | 225.7 ms | **215.5 ms** |
| RAM the start adds | 12.7 GB | 12.9 GB |
| card's own memory | 12.7 GB | 12.7 GB |
| processor clock | 5.18 GHz | 5.18 GHz |

Noise of this PC: four equal starts (`loop.ps1 noise`) gave 34.6, 34.6, 34.6 and 34.7 fps: **nothing smaller than 0.1 fps is a result there**. The card's drawing queue was 93 to 94% busy and compute 14%.

More switches, same PC and route, 3 laps each side against the usual build (unless it says otherwise), 30 December:

| Switch | Loop verdict | fps | 1% low | 0.1% low | frames over 50 ms | processor ms a frame |
|---|---|---|---|---|---|---|
| `LARP_TILE_QUEUE=1` | kept | 34.8 to **35.4** | 28.9 to **29.3** | 21.5 to **22.9** | 0.3 to 0.7 | 225.3 to **220.5** |
| `LARP_DEFER_LISTS=0 LARP_TILE_QUEUE=1` (both) | kept | 34.9 to **35.4** | 29.5 to **30.8** | 24.8 to **27.9** | 0.0 to 0.0 | 220.1 to **215.2** |
| `LARP_TILE_QUEUE=1` on top of `LARP_DEFER_LISTS=0` | kept | 35.0 to **35.4** | 29.3 to **30.4** | 25.3 to **26.5** | 0.0 to 0.0 | 214.8 to 214.6 |
| `LARP_RT_SLAB_HEAPS=0` | small | 34.8 to 35.0 | 27.8 to **29.5** | 19.3 to **24.6** | 1.0 to 0.3 | 219.3 to 222.3 |
| `LARP_SEND_AS_PREPARED_PARTS=4 LARP_SEND_AS_PREPARED_MIN_WEIGHT=64` | kept (RAM only: 13.9 to **12.5 GB**) | 35.1 to 35.0 | 28.7 to 28.2 | 20.2 to 19.6 | 0.3 to 0.7 | 220.4 to 221.4 |
| `LARP_SUBRENDER_WORKERS=6` | no change | 35.0 to 34.9 | 27.9 to 28.7 | 19.2 to 23.3 | 0.7 to 0.0 | 220.7 to 218.7 |
| `LARP_SUBRENDER_WORKERS=7` | no change | 35.0 to 34.9 | 29.8 to 29.7 | 27.5 to 26.6 | 0.0 to 0.0 | 220.8 to 222.8 |
| `LARP_ASYNC_COMPUTE=0` | no change (clock 7.3% apart) | 35.0 to 34.9 | 29.7 to 30.1 | 24.7 to 28.9 | 0.0 to 0.0 | 220.8 to 222.1 |
| `LARP_DESCRIPTOR_SINGLE_PASS=1 LARP_OPT_VIEW_MIRROR=1` | no change | 34.9 to 35.0 | 29.1 to 29.6 | 26.2 to 26.0 | 0.0 to 0.0 | 222.0 to 220.3 |
| `LARP_JOB_SPREAD=30` | worse | 34.9 to 35.1 | 29.6 to 29.1 | 26.1 to 22.9 | 0.0 to 0.3 | 224.3 to 224.1 |
| `LARP_THIN_SPIN_US=100` | worse | 35.1 to 35.0 | 28.6 to 29.6 | 19.9 to 26.0 | 0.3 to 0.0 | 222.3 to 222.9 |
| `LARP_INFLATE_CACHE_MB=2048` | worse | 35.0 to 34.8 | 29.2 to 23.6 | 24.2 to 8.4 | 0.3 to 2.0 | 222 to 222 |
| `LARP_THIN_THREADS=4` | worse | 35.0 to 34.9 | 30.2 to 28.4 | 27.1 to 21.1 | 0.0 to 0.7 | 220 to 216 |

The pair kept together gave the best laps of the session: **35.4 fps, 1% low 30.8**, with the card's drawing queue 96% busy. The CPU clock varied 7.3 to 7.8% between laps in two of the runs (free clock). The Radeon native renderer, the register switches and pictures were not tried in this report.

## What is missing here

Any other card, any other processor, 16 and 32 GB of RAM, Linux, other routes, and night for the first table. **Your result belongs on this page:** [CONTRIBUTE-BACK.md](CONTRIBUTE-BACK.md).

| Card | Processor, RAM | Official | Here | Who, when, link |
|---|---|---|---|---|
| RX 6800 | Xeon E5-2696 v3, 64 GB | 22.5 / 13.3 | 34.4 / 28.9 | the owner, 28 December 2026 |
| RX 7900 XTX | Ryzen 7 9800X3D, 32 GB | not measured | 34.8 / 29.3 | a contributor, 30 December 2026 (above) |
| *Intel Arc* | | | | *wanted* |
| *NVIDIA RTX* | | | | *wanted* |
| *RX 9000* | | | | *wanted* |

(real fps / 1% low, each with its own best settings)
