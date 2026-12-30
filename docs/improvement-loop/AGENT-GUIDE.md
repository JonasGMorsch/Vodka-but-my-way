# Guide for agents

You are asked to make the game run better on this PC. This is the way that worked. Read [AGENTS.md](../../AGENTS.md) and [CONTRIBUTING.md](../../CONTRIBUTING.md) first; where they differ from this page, they win.

## Never

- Start the game while the person is at the PC, unless they said so. Ask once, then run the whole batch.
- Touch saves, the person's own installation or their settings. The loop works in its own folder; leave it that way.
- Commit or upload anything from the results folder: caches, logs, shader files and packs hold data of the game.
- Report a gain without a repeat, or a drawing change without looking at pictures.
- Post, push, comment or open anything without the person's yes to that exact text.
- Run two games, or a build beside a measurement.

## Look first, 5 minutes

1. `.\scripts\improve\loop.ps1 check`. If it is not set up: `setup`, with the folders from the person. **Read its lines `renderer` and `conditions`.** On a card that can run it ([which](RADEON-NATIVE.md#which-card)) it has to say *Radeon native renderer* and *as ours* ([OUR-SETUP.md](../my-way/OUR-SETUP.md)); if not, make the pack before you measure anything.
2. What is the PC? Cores, RAM, card, driver. [FLAGS.md](FLAGS.md) says where such a PC usually has its limit, and what nobody has measured yet.
3. What is known? [FINDINGS.md](FINDINGS.md) has what was tried and **what did not help**, [SWITCHES.md](SWITCHES.md) every switch we tested with its default and verdict. Then the open pull requests and issues: somebody may have done it last night.

## Running it as an agent

- **Start it in the background, without a time limit.** One start takes about 2 minutes, a candidate 10 to 14, the first compile up to an hour. `improve -Most 1` does one candidate and ends. If your harness cuts it off all the same, nothing stays behind: the game, VIrage and the loggers end with it, and the next `improve` goes on.
- **It never waits for a key.** `setup` takes everything as options (`setup -?`); if one is missing it says which and ends.
- Every result has a second table: the processor's real clock, how busy the card's drawing, compute and copy queues were, memory of both, and the busiest threads. Watts, load and the card's clock need `-Sensors`.
- `loop.ps1 status` tells from anywhere whether a loop is at work and its last lines. Do not start a second one; it refuses (exit code 3). Exit code 1: nothing measured or something missing, and the last line says what.
- To read by program: `improve-state.json` (each verdict with its numbers), `RESULTS.md`, `loop.log`, and in `logs` the raw figures of each start, all in the results folder.
- A hang ends by itself after two silent minutes, a lost card or a crash after ten seconds.
- The clock is free unless they want it held. Tell them once that equal runs then differ more (power window, heat), and take the number of `noise` seriously.
- Ask the person before `-Clock fixed` (turns the turbo off in Windows' power plan while the loop flies) and `-Elevate` (administrator rights for the sensors). Both make better numbers.
- The game inherits priority and processor threads from you. The loop sets both back to normal; if you start the game in another way, do that too.

## The compiler: check this before you measure anything

Parts of this program are C and C++ (Opus sound, libdeflate). They need `clang-cl`. Without it they would be built with `cl.exe`: that works, is slower, and used to say so in one line of warning. Many people measured such a build without knowing. **Now a release build on Windows stops without clang.** Do not go around it.

```powershell
.\play\build.ps1 -Show        # what is here, what is missing
.\play\build.ps1 -Install     # fetches what is missing with Windows' own installer; ask the person first
.\play\build.ps1 -Name try1 -Quick
```

Worth: Opus 10% less time with the same sound to the bit, unpacking 2 to 4%, the whole game 1.2% fewer processor cycles on our PC.

**Quick builds for trying, the full build for keeping.** The release profile (`lto = "fat"`, one unit) takes long and gains little for a comparison. While you try things:

```powershell
.\play\build.ps1 -Name try1 -Quick      # minutes, to judge a change
.\play\build.ps1 -Name v1             # one piece (fat LTO), to play
```

Compare quick with quick and full with full, never one with the other. When a batch has proven itself, make one full build, measure it, and keep it as the last known good one. Leave profile-guided optimization for the very end: with it, every change moves everything.

## The loop

```
measure the noise -> find what the worst frames wait for -> change that one thing -> prove it off the game
   -> look at the picture -> measure it -> keep it or write down why not -> again
```

**1. Noise.** `loop.ps1 noise`. Below its number nothing is a result. If it is above 1 fps, find out why before going on: something else is running, the processor's clock wanders (`-Clock fixed`, see [README](README.md#a-fixed-clock-read-this)), or shaders are still being compiled.

**2. What do the frames wait for?** This is the step that found most of our gains. Averages did not tell us what to fix, and neither did lists of slow functions. Ask for one long frame, or one pause of the card:

- what did the card or the main thread wait for?
- who had to finish that, and what did *that* wait for?
- go on to the end of the chain. The cause is there, and it was often a wait of our own, not slow work.

The loop's table begins with it: the card's working time and gaps, and the line *in the long frames* with what all threads did there (Radeon native renderer). Then:

```powershell
.\scripts\improve\loop.ps1 trace
```

flies one lap and records 15 seconds of it: every switch between threads, who woke whom, and 1,000 samples a second for each core, with the call path of each sample and of each wait. It goes to memory first and ends as one packed file in `logs`. You get two chains, walked back from the thread that hands over the pictures and from the one that works most:

- **threads work one after the other:** the way to shorten a frame is here, in the threads and functions with the most ms *on the chain*. A thread that works much but is not on it holds up nobody;
- **waits that no thread of the game ended:** large, and the card's queues near 100%: the card is the limit. Large, and the queues are not busy: look for a wait of our own, a file or a timer;
- **ready, but no processor was free:** too many threads for this PC. Try fewer (`-Group cpu`).

`trace -Thread <name>` starts from another thread, `trace -Read <file>` reads a recording again without starting the game, `-Seconds 30` records longer. Function names need the build's `.pdb` beside it; "the game's own code" has none. **It needs administrator rights,** and Windows asks for them when it begins: tell the person first. Do not compare the fps of a traced lap with others.

**Then read [WAIT-CHAIN.md](WAIT-CHAIN.md).** `trace -Read <file> -Frame 1` takes the longest frame apart step by step, `-Function <name>` shows every call path through a function. It is the most useful page here.

**3. A candidate.** Prefer a switch that exists: add it to `scripts/improve/candidates.json` with what you expect and why. New code goes behind a switch of its own, off by default, so that one build can compare both. **Put a whole batch into one build**; each new build costs a compile and a warm-up.

**4. Prove it off the game first** when it is a function: record real inputs, run old and new over them, compare every result bit by bit, count nanoseconds. Most ideas end here, at no cost to anybody. Do not trust a faster function that gives other results in one case of a million.

**5. Look.** Anything that touches drawing: `scripts/improve/shots.ps1` beside a drive with the old and one with the new setting, same moments, side by side, whole frames and details. In motion too: flicker, trails and shadows do not show in one picture. A large gain is suspect until you have seen that nothing is missing.

**6. Measure.** `loop.ps1 improve` for the list; `loop.ps1 ab` for a build or two switches; `loop.ps1 laps` for switches the Radeon native renderer turns live. Six starts, or nine laps. No answer after that means *no change*, not more runs until it looks good.

**7. Decide by this order:** frames over 50 ms, then the 1% low, then fps, then processor time, then RAM. A gain further down never pays for a loss further up. Small gains that repeat are worth stacking: test the stack, for they do not simply add up.

**8. Write it down,** the failures above all: what, why you expected it, the numbers, the PC. A list of dead ends is worth more to the next agent than another 0.3 fps.

## Traps we fell into

| Trap | How to see it |
|---|---|
| **the turbo hides or invents a gain** | the result says when the clock differed between laps. Small steps cannot be judged like that: `setup -Clock fixed` |
| the switch never reached the game, both sides were the same | the game's log must name it; an exact tie is suspicious |
| the first run is slower (about 1 fps here) | the loop leaves it out; do so by hand too |
| a new file name for the program | AMD's driver keeps compiled shaders by name: a new name compiles everything anew. The loop gives all builds one name |
| the 60 Hz screen holds a lap at exactly 30.0 fps | look at the refresh rate of the screen it opens on |
| more shader waves must be faster | they were in 3 of 26 shaders. Time them |
| a faster build of the same code | check the compiler and its switches first, on both sides |
| a gain from missing work | step 5 |
| another shader key by accident | some switches change how shaders are translated: a long compile, and a comparison of two caches |

## Before you post anything

1. **Search first**, open and closed, pull requests and issues, by the function, the switch and the symptom. For an agent, the repository's API: `/api/v1/repos/ClemEsBot1/vodka-continued/pulls?state=all&limit=50&page=1`, and `/issues` likewise. Read the changes of anything close, not just its title.
2. **It exists already?** Do not open another. Offer the person a comment there with their numbers: card, driver, settings, method, before and after. Confirming or disproving somebody's change on another card is real work.
3. **It is new?** One problem, one pull request, small enough to read in ten minutes. A finding without code is an issue. Do not open one for each candidate: collect, and post what holds.
4. Say what you did not test. Use the [template](../../.github/pull_request_template.md) and its AI disclosure, with the name your harness reports.
5. Show the person the exact text and wait for their yes.

A maintainer has to read all of it. Many agents running this loop could bury this project in one day; do not be one of those.
