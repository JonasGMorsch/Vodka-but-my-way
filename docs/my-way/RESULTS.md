# Results: before and after

All on **one PC**: Radeon RX 6800 16 GB, Xeon E5-2696 v3 (18 cores, 36 threads), 64 GB DDR4-2133, Windows 11, driver 32.0.21045.35002. The processor's turbo is off and its clock held at 2.3 GHz **on purpose, for all sides**, so that small differences can be seen. Expect higher fps on a newer processor, and perhaps a smaller difference. Generated frames are never counted, but for the one line that says "presented".

## The whole, against the official release

![Real and presented fps, 1% low and 0.1% low of the official 1.1.4 and both renderers here](charts/whole.svg)

VIrage 0.7.3.post1, the last 45 s of `fast-drive` by day, to 3840x2160, FSR 4.1.2 performance and XeSS 2x on all sides, warm caches, 30 December. Official 1.1.4 as downloaded: four starts, 22.7 to 22.9 fps. Ours, on the same 1.1.4, by turns: two starts each, 30.3 and 30.4, 35.3 and 35.5.

| | official 1.1.4 | here, usual renderer | here, Radeon native renderer | native against official |
|---|---|---|---|---|
| real fps | 22.8 | 30.4 | **35.4** | +55% |
| presented fps, with XeSS 2x | 45.7 | 60.7 | **70.8** | +55% |
| 1% low | 13.7 | 24.9 | **30.2** | 2.2 times |
| 0.1% low | 10.9 | 20.0 | **27.9** | 2.6 times |
| longest frame, worst of all laps | 157 ms | 55 ms | **36 ms** | a quarter |
| frames over 50 ms a lap | 90 | 0.5 | **0** | none left |
| processor time a frame | 561 ms | 461 ms | **342 ms** | -39% |
| processor power | 94 W | 96 W | 95 W | the same, for half as many frames again |
| card power | 157 W | 174 W | 191 W | it waits less |
| RAM the start adds on the PC | 15.4 GB | 20.7 GB | **14.2 GB** | -1.2 GB |

(The card's power limit was 15% higher than on 28 December, for all three.)

**What was not the same on all sides:**
- **Size drawn:** the native renderer draws 1920x1080, exactly half of 4K. The official release and our usual renderer draw 1920x1088, because they round up to whole tiles of 16 pixels. That is 0.7% more pixels for them.
- **XeSS:** here it runs on a compute queue of its own, beside the drawing (async). The official 1.1.4 has no switch for that and runs it on the graphics queue.

Presented frames were counted where the program hands them to Windows, generated ones included. A 60 Hz screen cannot show 70 of them.

### What 31 December costs

Calmer hair, soft shadows without speckles and that day's mends, against the state before them: the Radeon native renderer, the same drive by day, processor at 2.3 GHz, three counted starts of each in turns, all on 31 December.

| | before | with all of it |
|---|---|---|
| real fps | 34.7 | **34.3** |
| 1% low | 29.5 | **28.9** |
| 0.1% low | 26.8 | 26.2 |
| longest frame, worst of three | 40 ms | 38 ms |
| frames over 50 ms | 0 | 0 |
| processor time a frame | 353 ms | 356 ms |
| card power | 185 W | 186 W |
| RAM the start adds on the PC | 14.3 GB | 14.3 GB |

By program: the sun's soft shadows 0.30 to 0.44 ms (all nine turns of their pattern in every frame), the surfaces with the hair in them 5.02 to 5.19 ms, the calmer movement of hair 0.05 ms on this route. With a head up close it is more: 0.1 to 0.3 ms for the movement. By night, under many lamps: not measured. (Another day than the table above: do not compare the two.)

### The same two days before, on 1.1.3

Three starts each, 28 December, before we took FSR 4.1 (a finer picture that costs more).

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

The official release uses its usual renderer here too, because it keeps its own native one closed on RX 6000 (as of 1.1.3; its 1.1.4 did the same in our runs). So the first two columns compare like with like. **The usual renderer here takes 3 to 5 GB more RAM than the release: a weak spot of ours.** The 15.0 GB are the Radeon native renderer with `LARP_LARGE_HEAP_MB=1024`, measured later, at 34.5 fps. The middle column was flown ten hours after the others.

### RAM, by itself

What the start of the game takes from the whole PC, large pages included. 64 GB PC, to 3840x2160.

| | RAM | |
|---|---|---|
| official 1.1.3 | 17.2 GB | 28 December |
| here, usual renderer | 20.7 GB | 28 December, with 6 GB in large pages |
| here, Radeon native renderer | 19.6 GB | 28 December, with 6 GB in large pages |
| the same, `LARP_LARGE_HEAP_MB=1024` | 15.0 GB | 28 December: as fast |
| builds of 29 December | 13.8 to 14.3 GB | three laps each; the last with a quick build |
| **30 December, on 1.1.4** | **14.2 GB** | two laps; the official 1.1.4 takes 15.4, our usual renderer 20.7 |

The card's own memory: 12.8 of 16 GB on 29 December.

**For a PC with 16 GB this is close and not enough yet.** Windows needs some GB as well, so part of it goes to the page file. How that plays is **not measured**: our PC has 64 GB, and some stores are larger there than they would be on yours. What to try: [MEMORY.md](MEMORY.md).

## Another PC: RX 7900 XTX (RDNA3), 31 December 2026

Ryzen 7 9800X3D (16 threads), 32 GB, RX 7900 XTX 24 GB, driver 32.0.32031.5009, Windows 11. Main `47c4f122`, full build with clang, free clock (about 5.16 GHz): **not comparable frame-for-frame with the tables above** — compare only the two sides on this PC. Noise of this PC: **0.4 fps** (`loop.ps1 noise`, the same build four times, 50.0 and 50.0 fps). Conditions as ours throughout (native renderer with a pack made for rdna3 here, FSR 4.1 performance to 3840x2160, XeSS 2x, lap-day).

| same build, 3 laps a side | fps | 1% low | longest ms | frames over 50 ms | processor ms |
|---|---|---|---|---|---|
| Radeon native renderer | 49.9 | 27.1 | 85 | 4.3 | 155 |
| usual renderer | 40.8 | 14.2 | 356 | 6.7 | 213 |
| native, PengVIn trial (`wide-tiles-pengvin`) | 50.1 | 26.3 | 122 | 4.0 | 156 |
| native, without (`ours:` above) | 49.7 | 22.9 | 116 | 6.3 | 154 |

The clock differed between the sides of both comparisons (the loop says so itself); the native-against-usual gap is far above the noise, the PengVIn fps difference (+0.4) sits exactly on it, favourable only in the lows. Full tables: [issue #5](https://github.com/JonasGMorsch/Vodka-but-my-way/issues/5).

The 31 December programs by themselves, on this card: with the ten step-6 programs removed from the swap folder (the way [RADEON-NATIVE.md](../improvement-loop/RADEON-NATIVE.md) says to go without them) the same drive read 50.5 real fps against 50.1 with them, 1% low 25.7 against 20.4, processor time identical at 154 ms a frame — a cost of about 0.4 real fps, exactly the noise of this PC, every lap without them at 50.5. On the RX 6800 the whole of 31 December measured 0.35 fps; here the programs alone sit at the same edge. What that buys back in speckles is the person's look, not this table.

Two long flights followed, one start each, the camera flown by VIrage while scripted captures were taken every 10 s: by day, 15 m 28 s from the first to the last log line with **0 ERROR lines and no lost card** (laps at 49.8 to 50.3 fps); by night, 15 m 04 s likewise (47.4 to 48.3 fps). The captures were looked at by the agent that ran them — sampled day and night frames show complete scenes: lit streets, traffic, shadows and signage drawn, nothing missing in the frames looked at. That is an agent's look at screenshots, **not** the picture proof `cards.ps1 accept` needs: the day/night judgement of the person at that PC, and wet asphalt under real rain, are still to come, so RDNA3 stays `trial` in `cards.json` until then.

One dead end worth recording: a VIrage route with `weather = "rain"` flies without an error on 0.7.3 but renders dry and sunny, the same picture as `lap-day`. Wet asphalt was not reached that way.

Also measured there, and **not** adopted: widening two `title_opt` kernels to AVX-512 (runtime-detected, AVX2 fallback) is 22% and 21% faster off-game where the work is large and bit-identical to the title's code, but the loop shows no measurable frame change alone or combined (50.0 against 49.8 fps, processor time identical). Branches and tables: [issue #6](https://github.com/JonasGMorsch/Vodka-but-my-way/issues/6).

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
| 30 Dec | nine shorter light and ray programs (full build, two laps a side) | 34.9 to 35.0: no difference | 29.8 to 29.2 | 189, 189 W |

These start below the 34.4 above because FSR 4.1 came in between: a finer picture that cost about 2.8 ms more a frame at first, 0.4 ms less since we shortened its programs. Laps of different sessions differ a little, so the lines do not chain exactly.

**The card's power is a measure of its own here.** This card may draw 200 W. At 151 W and "99% busy" it was mostly waiting. Each step that let two things run side by side brought it nearer.

Single changes with their numbers, and **what did not help**: [FINDINGS.md](../improvement-loop/FINDINGS.md). How the last two work: [GPU-FRAME.md](GPU-FRAME.md).

## What is missing here

Any other card, any other processor, 16 and 32 GB of RAM, Linux, other routes, and night for the first table. **Your result belongs on this page:** [CONTRIBUTE-BACK.md](CONTRIBUTE-BACK.md).

| Card | Processor, RAM | Official | Here | Who, when, link |
|---|---|---|---|---|
| RX 6800 | Xeon E5-2696 v3, 64 GB | 22.8 / 13.7 | 35.4 / 30.2 | the owner, 30 December 2026 |
| *Intel Arc* | | | | *wanted* |
| *NVIDIA RTX* | | | | *wanted* |
| *RX 7000, RX 9000* | | | | *wanted* |

(real fps / 1% low, each with its own best settings)
