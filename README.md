# Vodka, but my way

A community fork of [Vodka Continued](https://git.gtahub.st/ClemEsBot1/vodka-continued) about one thing: **making it fast, and showing everybody how it was done, so that you can go on from here.**

It holds all the code, the tools, the test results, the dead ends and the instructions for AI agents of several weeks of work on one ordinary old PC with an RX 6800. Everything is here on purpose: an agent that starts from zero needs weeks to find this again.

> **This is not an official release and no download.** There is no finished program here: you build it yourself. It holds no game files. You need your own copy of the game.

## Is it for my PC?

| Part | For whom | State |
|---|---|---|
| **Processor work:** fewer waits, less work a frame, cheaper sound, faster loading, less RAM moved | **everybody**, any card | measured on one Intel Xeon with 36 threads |
| **Graphics work:** our renderer, register spill, the order of the frame | **made for AMD Radeon.** Measured on an RX 6800 (RX 6000 family) | RX 7000 and 9000: made with them in mind, never run on one |
| **Ideas to carry over:** several queues at once, finding shaders that run out of registers, making shaders shorter, what may run beside what | **NVIDIA** too. The way of finding them is the same, the answers will not be: NVIDIA's compiler and queues behave differently | not tried. Somebody with an RTX is wanted |
| **The improvement loop:** tries one change at a time by itself and keeps what helps | **every card. We are most curious about Intel Arc:** nobody has tuned this for it, so that is where the loop can probably find the most | not tried on Arc. Be the first |

## What it brought

![Real fps, 1% low and 0.1% low of the official 1.1.3 and both renderers here](docs/my-way/charts/whole.svg)

*(Chart and table are from 28 December. The builds of the 29th are faster and need less RAM; both are renewed after the next full round of runs.)*

The same drive through the city on the same PC, real frames only (generated ones left out), processor held at 2.3 GHz on purpose, 1920x1088 to 3840x2160, 28 December:

| | official 1.1.3 | here, usual renderer | here, Radeon native renderer |
|---|---|---|---|
| real fps | 22.5 | **32.6** | **34.4** |
| 1% low | 13.3 | 26.5 | **28.9** |
| 0.1% low | 10.9 | 21.2 | **26.1** |
| frames over 50 ms in three laps | 326 | 1 | **0** |
| processor time a frame | 591 ms | 468 ms | **365 ms** |
| RAM the start takes from the PC | 17.2 GB | 20.7 GB | 19.6 GB; **14.3 GB** on 29 December |

**RAM is counted for the whole PC,** before and after the start, because Task Manager's list of programs leaves large pages out. The Radeon native renderer now takes about 3 GB less than the official release; the usual renderer still takes more, which is a weak spot of ours. **16 GB PCs: close, not there yet.** 14.3 GB and Windows itself do not fit into 16 without the page file, and nobody has tried it. [If you have such a PC, please do](docs/my-way/CONTRIBUTE-BACK.md).

After that came FSR 4.1 (a better picture that costs more), and then, each measured against the build before it with six laps:

| 29 December | real fps | 1% low | card |
|---|---|---|---|
| a third of the draw calls, empty work not sent | 32.5 -> 33.6 | 28.1 -> 29.0 | 179 -> 184 W |
| FSR runs beside the next frame | 33.6 -> 34.3 | 28.1 -> 29.0 | 182 -> 187 W |
| shadow maps drawn beside the lighting | 34.2 -> 34.6 | 29.1 -> 30.0 | 186 -> 188 W |

**All comparisons, with the processor side and the AMD side apart: [RESULTS.md](docs/my-way/RESULTS.md).**

(The last two with quick builds. Lines do not add up exactly: laps of different sessions differ a little.) **One PC, one route.** Your numbers will be others; please [send them](docs/my-way/CONTRIBUTE-BACK.md).

## Begin here

| You are | Go to |
|---|---|
| **an AI agent** | [AGENTS.md](AGENTS.md), then [docs/my-way/README.md](docs/my-way/README.md) |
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

- It is based on Vodka Continued **1.1.4** (merged 29 December; the new renderer, Multiplayer page and other 1.1.4 changes are in, while the speed work here remains as measured).
- The Radeon native renderer lost the graphics card six times on 27 December. One cause is found and closed; whether it was the only one is not proven. It is off by default.
- The newest change (shadow maps beside the lighting) is a few hours old. By day and by night the order was checked command by command, but rain and indoors were not.
- Linux and HDR are untested with these changes.

## Take it: every project may port this

**Everything here is available to every other repository:** other forks, other renderers, the projects this comes from. Take one switch, one fix or all of it. You do not have to ask.

**All we want is the credit.** Name this project with a link, in the commit or in your credits, and say which piece you took. That is not about fame: it is the best way for us to see what really works on other PCs, and it directs what we work on next. If you can, [tell us](docs/my-way/CONTRIBUTE-BACK.md) how it did for you, also when it did nothing.

For code the licence counts, GPL-3.0-or-later: keep the notices, and pass the source on. Methods, numbers and ideas are free for anybody. Much of this is other people's work: when you take such a piece, credit them as well ([MAP.md](docs/improvement-loop/MAP.md#not-ours) says whose it is).

## Whose work this is

Most of the program is **not ours**. It is VODKA by skuzadev and contributors, larp which it comes from, Vodka Continued by ClemEsBot1 and contributors, and for the Radeon native renderer Hustler by CoinTosser and contributors in its AMD version by Macko. Open pull requests of others are in here as well. All names are in [MAP.md](docs/improvement-loop/MAP.md#not-ours) and in [the README of Vodka Continued](docs/VODKA-CONTINUED.md#credits). If yours is missing or wrong, open an issue and it is corrected.

This is a **modified version**, changed by jonasgmorsch and AI agents between November and December 2026, and it is not supported by those projects: send problems of this fork here, not to them. The licence is **GPL-3.0-or-later**, as for the original: [LICENSE](LICENSE). Whoever passes it on, changed or not, passes on the source under the same licence.

Not affiliated with, or endorsed by, the makers of the game or of the console.
