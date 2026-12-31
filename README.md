# Vodka, but my way

A community fork of [Vodka Continued](https://git.gtahub.st/ClemEsBot1/vodka-continued) about one thing: **making it fast, and showing everybody how it was done, so that you can go on from here.**

It holds all the code, the tools, the test results, the dead ends and the instructions for AI agents of several weeks of work on one ordinary old PC with an RX 6800. Everything is here on purpose: an agent that starts from zero needs weeks to find this again.

> **This is not an official release and no download.** There is no finished program here: you build it yourself. It holds no game files. You need your own copy of the game.

## Is it for my PC?

| Part | For whom | State |
|---|---|---|
| **Processor work:** fewer waits, less work a frame, cheaper sound, faster loading, less RAM moved | **everybody**, any card | measured on one Intel Xeon with 36 threads |
| **Our native renderer** | **meant for everybody:** Radeon RX 6000 and newer, GeForce RTX 30 and newer, Intel Arc | played and measured on an RX 6800. Its files can be made for all of these; nobody has run it on the others yet, as far as we know. [Card by card](docs/improvement-loop/RADEON-NATIVE.md#which-card) |
| **Graphics tuning:** register spill, shorter shaders, the order of the frame | **AMD Radeon** | measured on an RX 6800. RX 7000 and 9000: made with them in mind, never run on one |
| **Ideas to carry over:** several queues at once, finding shaders that run out of registers, making shaders shorter, what may run beside what | **NVIDIA** too. The way of finding them is the same, the answers will not be: NVIDIA's compiler and queues behave differently | not tried. Somebody with an RTX is wanted |
| **The improvement loop:** tries one change at a time by itself and keeps what helps | **every card. We are most curious about Intel Arc:** nobody has tuned this for it, so that is where the loop can probably find the most | not tried on Arc. Be the first |

## What it brought

![Real and presented fps, 1% low and 0.1% low of the official 1.1.4 and both renderers here](docs/my-way/charts/whole.svg)

The same drive through the city on the same PC, processor held at 2.3 GHz on purpose, 1080p to 4K with FSR 4.1 performance and XeSS 2x on all sides, 30 December. All numbers are of real frames, but for the line of presented ones:

| | official 1.1.4 | here, usual renderer | here, Radeon native renderer |
|---|---|---|---|
| real fps | 22.8 | **30.4** | **35.4** |
| presented fps, with XeSS 2x | 45.7 | 60.7 | **70.8** |
| 1% low | 13.7 | 24.9 | **30.2** |
| 0.1% low | 10.9 | 20.0 | **27.9** |
| frames over 50 ms in a lap of 45 s | 90 | 0 to 1 | **0** |
| longest frame | 157 ms | 55 ms | **36 ms** |
| processor time a frame | 561 ms | 461 ms | **342 ms** |
| RAM the start takes from the PC | 15.4 GB | 20.7 GB | **14.2 GB** |

(Four laps of the official release, two of each renderer here.)

**RAM is counted for the whole PC,** before and after the start, because Task Manager's list of programs leaves large pages out. The Radeon native renderer now takes about 1 GB less than the official release; the usual renderer still takes more, which is a weak spot of ours. **16 GB PCs: close, not there yet.** 14.2 GB and Windows itself do not fit into 16 without the page file, and nobody has tried it. [If you have such a PC, please do](docs/my-way/CONTRIBUTE-BACK.md).

Some of the steps on the way, each measured against the build before it with six laps:

| 29 December | real fps | 1% low | card |
|---|---|---|---|
| a third of the draw calls, empty work not sent | 32.5 -> 33.6 | 28.1 -> 29.0 | 179 -> 184 W |
| FSR runs beside the next frame | 33.6 -> 34.3 | 28.1 -> 29.0 | 182 -> 187 W |
| shadow maps drawn beside the lighting | 34.2 -> 34.6 | 29.1 -> 30.0 | 186 -> 188 W |

30 December, on 1.1.4: a long drive of seven laps gave **37.3 real fps, 1% low 24.4, no error**, the card at 195 W on average (its limit raised by the owner to 230 W). A longer and lighter route than the one of the tables: do not compare the two.

**All comparisons, with the processor side and the AMD side apart: [RESULTS.md](docs/my-way/RESULTS.md).**

(The last two with quick builds. Lines do not add up exactly: laps of different sessions differ a little.) **One PC, one route.** Your numbers will be others; please [send them](docs/my-way/CONTRIBUTE-BACK.md).

## New on 31 December

All of this is in the Radeon native renderer and **on by default**. Looked at in play on one RX 6800, at 4K with FSR 4.1 performance and XeSS 2x. On other cards nobody has seen it yet.

- **Hair that moves is no longer full of noise.** The game tells the upscaler for each pixel how its own strand moves, and the strand beside it swings another way: a tenth of the neighbours differ by more than five pixels, on skin it is a hundredth of one. So the upscaler looked for the frames before in all the wrong places. Now a lock moves as one (`LARP_PC_HAIR_MOTION`). No blur is added by this. 0.1 ms with a head up close, 0.3 ms with hair all over the screen.
- **Strands, their shadows and the sun's soft shadows** are drawn with a pattern of which the game shows a part in each frame, for its console's upscaler to average. Others show it as speckles where something moves. The dice of the strands go round evenly now, and soft shadows take all nine turns of their pattern in every frame, three where there is no edge. The game's blur over hair goes along the strands and not across them. **All of this day together costs 0.35 real fps** (34.7 to 34.3 on the drive by day, 1% low 29.5 to 28.9, no frame over 50 ms on either side); the sun's shadows are 0.14 ms of it. Radeon RX 6000, 7000 and 9000 get all ten of them, GeForce RTX and Arc five (not the shadows on hair). These are shader files: run [`play\make-native.ps1`](docs/improvement-loop/RADEON-NATIVE.md) again, it adds only what is missing.
- **XeSS upscaling** beside FSR, chosen in the settings (F10) while you play. So are frame generation on and off, texture sharpness, anisotropic filtering and full-detail reflections.
- **Water by night was black** at Ultra and with full-detail reflections. Mended.
- **Dark dots in reflecting windows** are gone.
- **XeSS frame generation:** generates and shows its pictures on a queue and a thread of its own by default.
- **The map** has all its frames at once, PC settings and *Quit game* take the pad behind another window, and the window has its icon.
- **What did not help hair,** so that nobody has to try it again: smoothing the picture before the upscaler (soft, and the noise stays; `LARP_PC_COMBED` is still there, off), and dice that never change (ropes that pop in and out).

## New on 30 December

- **The Radeon native renderer in one command:** [`play\make-native.ps1`](docs/improvement-loop/RADEON-NATIVE.md) makes its shader files from your own game, for Radeon RX 6000 and newer, GeForce RTX 30 and newer and Intel Arc. Windows' own PowerShell and nothing like Python; no second project to find any more: Hustler's pack maker, by CoinTosser and Macko, [is in here](tools/pack-base/README.md).
- **clang is required now.** Without it Windows builds were slower and only a warning said so. [`play\build.ps1`](play/README.md) builds as ours is built and offers to fetch what is missing.
- **Our exact conditions, for everybody:** [OUR-SETUP.md](docs/my-way/OUR-SETUP.md). The play script and the loop take them by themselves.
- **Based on Vodka Continued 1.1.4** now, brought in by [thiagohille](https://github.com/JonasGMorsch/Vodka-but-my-way/pull/1). With the Radeon native renderer it did not start at first; that is mended.
- **Fewer freezes when the card's memory is full** (Radeon native renderer): textures from files give way first. With 3 GB of the card taken by another program, the stops fell to about a third. Without that nothing changes.
- **Pause menu:** *PC settings* with a gear, and *Quit game* (asks once). Works with a controller.
- **Film scenes:** the strip of old picture under the top black bar is gone.
- **No more pictures than your screen can show** when frame generation is on.
- **"Full-detail reflections" of 1.1.4 did nothing in our build of it,** it failed with one line in the log. Mended; costs about 0.5 fps, off by default.
- **Low global illumination** no longer throws away the light of the frames before, which made it flicker: 14 and 29% calmer in two places. (After PengVIn. In the usual renderer; for the native one it needs a program made anew.)
- **Nine shorter light and ray programs** after PengVIn, optional: 0.35 ms less by program, no fps we could measure. [How and what](docs/my-way/SHADERS.md#shorter-programs-after-pengvin-30-december).
- **The test runs looked worse than the game:** VIrage 0.7.3 moves its camera unevenly. The loop reads VIrage 1.0.0 as well, where it is smooth. [Which one](docs/improvement-loop/README.md#begin).

## Play it as we do

The numbers above come from one setup. With another one you get something else, so please begin with this:

- **the Radeon native renderer,** on RTX 30 and newer and Intel Arc as well; there you may be the first. It needs shader files made once from your own game: [`play\make-native.ps1`](docs/improvement-loop/RADEON-NATIVE.md), one command. Our scripts no longer start the other renderer without saying so;
- **FSR 4.1, performance**, to 3840x2160, for the upscaling;
- **XeSS frame generation, 2x**: it leaves no trail behind cars at speed, FSR's does.

**[OUR-SETUP.md](docs/my-way/OUR-SETUP.md)** has every setting, the two commands that set them, and what to know about a free processor clock.

## Begin here

| You are | Go to |
|---|---|
| **an AI agent** | [AGENTS.md](AGENTS.md), [OUR-SETUP.md](docs/my-way/OUR-SETUP.md), then [docs/my-way/README.md](docs/my-way/README.md) |
| a player who wants the best settings for this PC | [the improvement loop](docs/improvement-loop/README.md): one script, no programming |
| somebody who wants to play with a build of this | [BUILD.md](docs/my-way/BUILD.md), then [play/](play/README.md): starts the best build you have, and switches to a better one |
| somebody who wants to make it faster | [the knowledge base](docs/my-way/README.md) |
| somebody with a result, a fault or a fix | [CONTRIBUTE-BACK.md](docs/my-way/CONTRIBUTE-BACK.md) |

## Which AI model for which work

This is the owner's advice after weeks with several of them, not a benchmark:

- **Claude Opus 5.6** for development: new code, finding causes in traces, changes to the renderer, proofs. 258 of the commits here name it.
- **DeepSeek Flash 4.1 1214** is enough for flag tuning and for running tests: start the loop, read its tables, try the next switch, write the result down. It also wrote part of the earlier code here.

Whatever you use: the rules are the same, and the person at the PC has the last word.

## Everything that is in here

| Topic | What | Read |
|---|---|---|
| **Results** | before and after, for the processor and for the card | [RESULTS](docs/my-way/RESULTS.md) |
| **Improvement loop** | starts the game by itself, flies a route, tries a change, keeps what beats the noise, goes on after a crash | [README](docs/improvement-loop/README.md), [for agents](docs/improvement-loop/AGENT-GUIDE.md) |
| **Flag tuning** | about 150 switches with what each one did here, and what to try on your kind of PC | [SWITCHES](docs/improvement-loop/SWITCHES.md), [FLAGS](docs/improvement-loop/FLAGS.md) |
| **Wait chain** | what did this one long frame wait for, and what did that wait for? How most gains were found | [WAIT-CHAIN](docs/improvement-loop/WAIT-CHAIN.md) |
| **The frame on the card** | how to take it apart, its queues, frame N beside N+1, shadows beside lighting, rays and frame generation on queues of their own, and how to prove a new order | [GPU-FRAME](docs/my-way/GPU-FRAME.md) |
| **Shaders** | register spill, shorter programs with the same result, FSR 4.1 made faster, packs, and what to do when one is missing | [SHADERS](docs/my-way/SHADERS.md) |
| **Processor** | large jobs in parallel, locks and wake-ups, hot spots of the game's own code | [CPU](docs/my-way/CPU.md) |
| **Memory** | RAM and card memory counted honestly, what is copied each frame, loading | [MEMORY](docs/my-way/MEMORY.md) |
| **Sound** | cheaper decoding, reverb and filters, and what a graphics card can do for sound | [SOUND](docs/my-way/SOUND.md) |
| **Building** | clang for the C parts, quick and full builds, keeping the driver's shader cache | [BUILD](docs/my-way/BUILD.md) |
| **Radeon native renderer** | draws from the engine's own data, without translating the console's commands (`LARP_DIRECT=1`) | [RADEON-NATIVE](docs/improvement-loop/RADEON-NATIVE.md) |
| **Playing** | one script for the best build, a list of builds with their numbers, one word to go back | [play/](play/README.md) |
| **Tools** | more than 1,300 scripts for traces, frames, shaders and packs | [tools/](tools/README.md) |
| **Lessons** | the mistakes that cost us days | [LESSONS](docs/my-way/LESSONS.md) |
| **History** | the run log, plans and tries as they were written, wrong turns included | [docs/history](docs/history/README.md) |
| **Map** | which topic is in which files and commits, and whose work it is | [MAP](docs/improvement-loop/MAP.md) |

## Known faults and what is not done

- It is based on Vodka Continued **1.1.4**. The usual renderer was flown with it by day on one route only; HDR, Linux, multiplayer and the launcher not at all.
- The Radeon native renderer lost the graphics card six times on 27 December. One cause is found and closed; whether it was the only one is not proven. It needs a pack, so the program alone starts the usual renderer; our scripts start the native one.
- Shadow maps beside the lighting, and the shorter programs: compared by day and by night, but not in rain, at sea or indoors.
- **Grain** at the edges of moving shadows: the sun's are mended in the Radeon native renderer (31 December), the usual renderer still has it. **Lamps' shadows on hair** still flicker: the same cause, a fix is written but not looked at. Grain in reflections: cause not found.
- **The tables above are from before 31 December.** With that day's hair, shadows and mends the same drive is 0.35 real fps slower ([measured](docs/my-way/RESULTS.md#what-31-december-costs)); by night, under many lamps, it is not measured.
- **The shader files `make-native.ps1` makes are newer than those of our numbers** and were not yet flown with the native renderer. What differs: [RADEON-NATIVE.md](docs/improvement-loop/RADEON-NATIVE.md#known-faults).
- When the card's memory is full (about 15 of 16 GB after some minutes at 4K here) there can still be stops.
- **Coming from the official version,** shaders compile once anew: our translator and some shader files differ. The release guard `v072_cache_compat` lists our files beside the official ones since 30 December.
- Linux and HDR are untested with these changes.

## Take it: every project may port this

**Everything here is available to every other repository:** other forks, other renderers, the projects this comes from. Take one switch, one fix or all of it. You do not have to ask.

**All we want is the credit.** Name this project with a link, in the commit or in your credits, and say which piece you took. That is not about fame: it is the best way for us to see what really works on other PCs, and it directs what we work on next. If you can, [tell us](docs/my-way/CONTRIBUTE-BACK.md) how it did for you, also when it did nothing.

For code the licence counts, GPL-3.0-or-later: keep the notices, and pass the source on. Methods, numbers and ideas are free for anybody. Much of this is other people's work: when you take such a piece, credit them as well ([MAP.md](docs/improvement-loop/MAP.md#not-ours) says whose it is).

## Whose work this is

Most of the program is **not ours**. It is VODKA by skuzadev and contributors, larp which it comes from, Vodka Continued by ClemEsBot1 and contributors, and for the Radeon native renderer Hustler by CoinTosser and contributors in its AMD version by Macko. Some shaders have the shape of those of PengVIn by Panzanella and contributors. Open pull requests of others are in here as well. All names are in [MAP.md](docs/improvement-loop/MAP.md#not-ours) and in [the README of Vodka Continued](docs/VODKA-CONTINUED.md#credits). If yours is missing or wrong, open an issue and it is corrected.

This is a **modified version**, changed by jonasgmorsch and AI agents between November and December 2026, and it is not supported by those projects: send problems of this fork here, not to them. The licence is **GPL-3.0-or-later**, as for the original: [LICENSE](LICENSE). Whoever passes it on, changed or not, passes on the source under the same licence.

Not affiliated with, or endorsed by, the makers of the game or of the console.
