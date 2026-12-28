# The improvement loop: make the game faster on your own PC

One script starts the game, flies the same route again and again, tries one change at a time, keeps what is really better and writes down what is not. Everything in this branch was found this way, on one PC. Your PC is a different one, with other limits, so it will find other things.

**You need:** Windows 11, your own working installation of the game and of Vodka Continued, Python 3.10 or newer, [VIrage 0.7.3.post1](https://github.com/VIrage-bench/VIrage/releases/tag/v0.7.3.post1) (unpacked anywhere) and an SSD with 40 GB free. No programming.

| You are | Read |
|---|---|
| a player who wants the best settings for this PC | this page, then [FLAGS.md](FLAGS.md) |
| an agent, or somebody who gives this to one | [AGENT-GUIDE.md](AGENT-GUIDE.md) |
| on an RX 6000 or newer and want the direct renderer | [DIRECT-RENDERER.md](DIRECT-RENDERER.md) |
| curious what helped, what did not and how we know | [FINDINGS.md](FINDINGS.md) |
| reviewing the branch, or taking one piece out of it | [MAP.md](MAP.md), with the credits |

## Begin

In a PowerShell window, in the checkout:

```powershell
python scripts/improve/loop.py setup
```

It asks for four folders: the build, the game, VIrage, and one for results outside the checkout. Then:

```powershell
python scripts/improve/loop.py noise
```

This flies the same build five times (about 10 minutes when the shaders are compiled, much longer the first time) and tells you how much your PC differs **from itself**. Nothing smaller than that is a result.

```powershell
python scripts/improve/loop.py improve
```

This tries the list in `scripts/improve/candidates.json`, about 12 minutes each. Stop it whenever you like (Ctrl+C) and start it again: it goes on where it was. `--group cpu`, `--group ram`, `--group card` or `--group stutter` tries only what aims at that limit; [FLAGS.md](FLAGS.md) says how to find yours.

```powershell
python scripts/improve/loop.py improve --status
```

shows what was kept. The line `kept so far` has the switches: they are environment variables, to be set before the game is started.

## What it does for you

- **It starts the game and gets it into the world by itself.** Every run is a new game without a save. **Your saves are neither read nor written.**
- **It flies any route.** The usual one is the last 45 seconds of VIrage's `fast-drive`, through the densest streets, by night (`lap-night`) or by day (`lap-day`). For a place of your own, write points into a text file (`x y z pitch heading seconds`, one a line) and run `loop.py route <name> <file>`, then `--track <name>`.
- **It measures what matters:** real fps without generated pictures, 1% and 0.1% lows, the longest frame, frames over 50 ms, the processor time each frame costs, and how much RAM the game holds. With LibreHardwareMonitor also watts and load of processor and card (see below).
- **It is hard to fool.** Neither side always goes first, the first start does not count, and a change has to beat the scatter between equal runs. Stutters count before averages: more fps with more long frames is worse, not better.

## Watts and load

Download [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases), then run `setup` again with `--sensors <folder>\LibreHardwareMonitorLib.dll` in an **administrator** window. Without it everything else still works.

## Rules that save you a wasted evening

1. Nothing else runs meanwhile: no browser, no build, no recording. The PC is not used.
2. Change one thing at a time. The script does; do it by hand too.
3. A gain is only a gain once you have **looked at the picture**. Our largest "gain" was missing light on the roads.
4. The first start with a new build, a new driver or a shader switch compiles for a long time. That is normal and does not count.
5. If the graphics card stops answering (black for a moment, then the desktop), the loop says so and calls that change failed. Send us the log.

## Share it

```powershell
python scripts/improve/loop.py report
```

makes `REPORT.md` with your PC's parts and your results, without your name, your PC's name or your folders. **Read it before you post it.** A result of "no change on a GTX 1660" is worth as much as a gain: nobody has to try it again.

**Before you open a pull request or an issue, search the open and closed ones.** If somebody has the same change, add your numbers there. Ten people posting the same finding buries the maintainers, and the finding with it. [AGENT-GUIDE.md](AGENT-GUIDE.md#before-you-post-anything) has the steps.
