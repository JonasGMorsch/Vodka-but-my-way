# The improvement loop: make the game faster on your own PC

One script starts the game, flies the same route again and again, tries one change at a time, keeps what is really better and writes down what is not. Everything in this branch was found this way, on one PC. Your PC is a different one, with other limits, so it will find other things.

**You need:** Windows 11, your own working installation of the game and of Vodka Continued, [VIrage 0.7.3.post1](https://github.com/VIrage-bench/VIrage/releases/tag/v0.7.3.post1) or 1.0.0 (unpacked anywhere; which one: below) and an SSD with 40 GB free. No programming, and nothing else to install: the loop is a script for the Windows PowerShell 5.1 every Windows has.

| You are | Read |
|---|---|
| **everybody, first** | [OUR-SETUP.md](../my-way/OUR-SETUP.md): the conditions all our numbers come from. `setup` sets them |
| a player who wants the best settings for this PC | this page, then [FLAGS.md](FLAGS.md) |
| an agent, or somebody who gives this to one | [AGENT-GUIDE.md](AGENT-GUIDE.md) |
| **on a Radeon RX 6000, GeForce RTX 30, Intel Arc A or newer** | [RADEON-NATIVE.md](RADEON-NATIVE.md): make the native renderer's pack, then `setup -Pack <folder>`. Without it `setup` stops, unless you say `-Usual` |
| **looking for what holds a frame** | [WAIT-CHAIN.md](WAIT-CHAIN.md): the way most of our gains were found, step by step |
| looking for one switch, or about to test one | [SWITCHES.md](SWITCHES.md): some 150 we tried, their defaults, and what came of it |
| curious what helped, what did not and how we know | [FINDINGS.md](FINDINGS.md) |
| reviewing the branch, or taking one piece out of it | [MAP.md](MAP.md), with the credits |

## Begin

In a PowerShell window, in the checkout (if Windows refuses to run scripts: `Set-ExecutionPolicy -Scope Process Bypass`, which holds for this window only):

```powershell
.\scripts\improve\loop.ps1 setup
```

It asks for the folders: the build, the game, VIrage, Vodka's data folder (from there it copies the game's own `settings.xml` and your `settings.ini`, nothing else) and one for results outside the checkout. The build needs its runtimes beside it (`scripts/get-runtimes.ps1 -Destination <folder of the build>`).

**Which VIrage?** `noise`, `improve` and `ab` read both. **0.7.3 moves its camera unevenly:** it stands still for a few frames and then jumps, so the runs look as if the game stuttered although the frame times are even. fps and lows are not touched by it. **1.0.0 places the camera at every frame and is smooth.** Two things to know about 1.0.0: `laps` and `trace` do not work with it yet, and in our runs black bars of a cutscene slid in after half a minute, cause unknown. Never compare a run of one with a run of the other.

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
- **It flies any route.** The usual one is the last 45 seconds of VIrage's `fast-drive`, through the densest streets, by night (`-Track lap-night`) or by day (`lap-day`, what `setup` takes). For a place of your own, write points into a text file (`x y z pitch heading seconds`, one a line) and run `loop.ps1 route <name> <file>`, then `-Track <name>`.
- **It measures under our conditions, so that results can be compared:** the native renderer, FSR performance to 3840x2160, XeSS frame generation 2x. Your own settings file is not touched. To measure the game as *you* play it: `setup -MyPicture`, `-Settings <file>`, `-Resolution`. `check` and every result say what is not as ours.
- **It measures what matters:** real fps (generated pictures are recognised and left out), 1% and 0.1% lows, the longest frame, frames over 50 ms, the processor time each frame costs, and how much RAM the start takes from the PC, large pages included. A second table shows what was used: the processor's real clock, how busy the card's drawing, compute and copy queues were, memory of both, and the threads that work most. Windows itself gives these, on every card. With LibreHardwareMonitor also watts, load and the card's clock (see below). For the Radeon native renderer also the card's working time and gaps a frame, and what all threads did in the long frames: that is where the next idea comes from.
- **It shows what a frame waits for:** `loop.ps1 trace` records 15 seconds of the drive and follows the waits from thread to thread to their end, with the call path of each. No other tool is needed: [WAIT-CHAIN.md](WAIT-CHAIN.md).
- **It can be cut off at any time.** The game, VIrage and the loggers end with it, a hang or a lost graphics card ends that start at once, and `improve` goes on where it was. It is made for agents.
- **It shows the performance panel** in every run, the same on both sides.
- **It is hard to fool.** Neither side always goes first, the first start does not count, and a change has to beat the scatter between equal runs. Stutters count before averages: more fps with more long frames is worse, not better.

## Watts and load

Download [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases), then run `setup` again with `-Sensors <folder>\LibreHardwareMonitorLib.dll` in an **administrator** window, or with `-Elevate`, which asks Windows for those rights for the sensors alone. Without it everything else still works; only the processor's watts are missing.

## A fixed clock: read this

**A free clock is the default, and right for playing and for large differences:** your PC at its best. The price is that equal runs differ more, for the reasons below. Hold the clock when you want to prove something small.

**The turbo can hide a real gain, or show you one that is not there.** An Intel processor may draw much more power than it is made for (PL2), but only for a time window; then it falls back to its lasting limit (PL1). Which part of a lap lands in that window depends on what the PC did before, and on how warm it is. AMD's boost follows heat and power in the same way. So the same build is faster or slower by chance.

What that was on our PC, a processor made for 145 W: with the turbo on it sat at its limit, 131 to 154 W, and its clock went from 2.9 to 3.17 GHz **within one lap**. That is 9%. Most of our gains were about 1%. Until 24 December we tested like that, and much of the comparing told us nothing. With the clock held, every lap is at exactly 2.30 GHz, at 87 to 104 W, far from any limit.

It matters most on PCs close to their heat or power limit: laptops, small cases, many cores. And it matters for exactly this kind of work, small steps that add up.

```powershell
.\scripts\improve\loop.ps1 setup -Clock fixed
```

turns the turbo off in Windows' power plan while the loop flies, and puts it back at the end, also when the loop is killed. It is off unless you ask, because it is a setting of your PC. The loop tells you when the clock was not the same in all laps.

There is a second reason: **a slower processor makes slow code cost more,** so you, your agent and the trace see it sooner. The fps are lower than in play. Compare only runs with the same clock.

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
