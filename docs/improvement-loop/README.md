# The improvement loop: make the game faster on your own PC

One script starts the game, flies the same route again and again, tries one change at a time, keeps what is really better and writes down what is not. Everything in this branch was found this way, on one PC. Your PC is a different one, with other limits, so it will find other things.

**You need:** Windows 11, your own working installation of the game and of Vodka Continued, [VIrage 0.7.3.post1](https://github.com/VIrage-bench/VIrage/releases/tag/v0.7.3.post1) (unpacked anywhere) and an SSD with 40 GB free. No programming, and nothing else to install: the loop is a script for the Windows PowerShell 5.1 every Windows has.

| You are | Read |
|---|---|
| a player who wants the best settings for this PC | this page, then [FLAGS.md](FLAGS.md) |
| an agent, or somebody who gives this to one | [AGENT-GUIDE.md](AGENT-GUIDE.md) |
| on an RX 6000 or newer and want the direct renderer | [DIRECT-RENDERER.md](DIRECT-RENDERER.md) |
| looking for one switch, or about to test one | [SWITCHES.md](SWITCHES.md): some 150 we tried, their defaults, and what came of it |
| curious what helped, what did not and how we know | [FINDINGS.md](FINDINGS.md) |
| reviewing the branch, or taking one piece out of it | [MAP.md](MAP.md), with the credits |

## Begin

In a PowerShell window, in the checkout (if Windows refuses to run scripts: `Set-ExecutionPolicy -Scope Process Bypass`, which holds for this window only):

```powershell
.\scripts\improve\loop.ps1 setup
```

It asks for the folders: the build, the game, VIrage, Vodka's data folder (from there it copies the game's own `settings.xml` and your `settings.ini`, nothing else) and one for results outside the checkout. The build needs its runtimes beside it (`scripts/get-runtimes.ps1 -Destination <folder of the build>`).

**Save yourself the first long compile:** `-Cache <the cache you play with> -Name <the file name of the program you play with>`. AMD's driver keeps compiled shaders by that name.

Then:

```powershell
.\scripts\improve\loop.ps1 noise
```

This flies the same build five times (about 10 minutes when the shaders are compiled, much longer the first time with a new cache) and tells you how much your PC differs **from itself**. Nothing smaller than that is a result.

```powershell
.\scripts\improve\loop.ps1 improve
```

This tries the list in `scripts/improve/candidates.json`, about 12 minutes each. Stop it whenever you like (Ctrl+C) and start it again: it goes on where it was. `-Group cpu`, `-Group ram`, `-Group card` or `-Group stutter` tries only what aims at that limit; [FLAGS.md](FLAGS.md) says how to find yours.

```powershell
.\scripts\improve\loop.ps1 improve -Status
```

shows what was kept; `loop.ps1 status` whether a loop is at work and its last lines. The line `kept so far` has the switches: they are environment variables, to be set before the game is started.

## What it does for you

- **It starts the game and gets it into the world by itself.** Every run is a new game without a save. **Your saves are neither read nor written.**
- **It flies any route.** The usual one is the last 45 seconds of VIrage's `fast-drive`, through the densest streets, by night (`lap-night`) or by day (`lap-day`). For a place of your own, write points into a text file (`x y z pitch heading seconds`, one a line) and run `loop.ps1 route <name> <file>`, then `-Track <name>`.
- **It measures the game as you play it:** your upscaler, your frame generation, your picture settings. After changing them run `setup` again, or give another file with `-Settings`. The output size is `-Resolution` (2560x1440 if you say nothing).
- **It measures what matters:** real fps (generated pictures are recognised and left out), 1% and 0.1% lows, the longest frame, frames over 50 ms, the processor time each frame costs, and how much RAM the start takes from the PC, large pages included. A second table shows what was used: the processor's real clock, how busy the card's drawing, compute and copy queues were, memory of both, and the threads that work most. Windows itself gives these, on every card. With LibreHardwareMonitor also watts, load and the card's clock (see below). For the direct renderer also the card's working time and gaps a frame, and what all threads did in the long frames: that is where the next idea comes from.
- **It shows what a frame waits for:** `loop.ps1 trace` records 15 seconds of the drive and follows the waits from thread to thread to their end. No other tool is needed.
- **It can be cut off at any time.** The game, VIrage and the loggers end with it, a hang or a lost graphics card ends that start at once, and `improve` goes on where it was. It is made for agents.
- **It shows the performance panel** in every run, the same on both sides.
- **It is hard to fool.** Neither side always goes first, the first start does not count, and a change has to beat the scatter between equal runs. Stutters count before averages: more fps with more long frames is worse, not better.

## Watts and load

Download [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases), then run `setup` again with `-Sensors <folder>\LibreHardwareMonitorLib.dll` in an **administrator** window, or with `-Elevate`, which asks Windows for those rights for the sensors alone. Without it everything else still works; only the processor's watts are missing.

## A fixed clock

`setup -Clock fixed` turns the processor's turbo off while the loop flies. A processor that has warmed up clocks lower than a cold one, and that is larger than most gains: on our PC equal runs then lie closer together. It is a setting of Windows' power plan, so it is off unless you ask for it. What it was is written down and put back at the end, also when the loop is killed. **That is also the point of it:** a slower processor makes slow code cost more, so you, your agent and the traces see it sooner. The numbers are lower than in play; compare only runs with the same clock.

## Rules that save you a wasted evening

1. Nothing else runs meanwhile: no browser, no build, no recording. The PC is not used.
2. The window opens on a screen with more than 60 Hz, if there is one (`LARP_DISPLAY`). With generated pictures a 60 Hz screen holds the game at exactly 30 fps; the loop warns when it sees that.
3. Change one thing at a time. The script does; do it by hand too.
4. A gain is only a gain once you have **looked at the picture**. Our largest "gain" was missing light on the roads.
5. The first start with a new build, a new driver or a shader switch compiles for a long time. That is normal and does not count.
6. If the graphics card stops answering (black for a moment, then the desktop), the loop says so and calls that change failed. Send us the log.

## Share it

```powershell
.\scripts\improve\loop.ps1 report
```

makes `REPORT.md` with your PC's parts and your results, without your name, your PC's name or your folders. **Read it before you post it.** A result of "no change on a GTX 1660" is worth as much as a gain: nobody has to try it again.

**Before you open a pull request or an issue, search the open and closed ones.** If somebody has the same change, add your numbers there. Ten people posting the same finding buries the maintainers, and the finding with it. [AGENT-GUIDE.md](AGENT-GUIDE.md#before-you-post-anything) has the steps.
