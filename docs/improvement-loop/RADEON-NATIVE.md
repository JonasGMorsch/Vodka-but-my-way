# The Radeon native renderer (RX 6000 and newer)

**This is the renderer we play and measure with.** On a Radeon RX 6000 or newer, begin here: [OUR-SETUP.md](../my-way/OUR-SETUP.md). It is still experimental, and the program alone does not start it, because it needs files made from your game (`LARP_DIRECT=1` and the pack below); [play/manual.ps1](../../play/README.md) and `loop.ps1 setup -Pack` do.

It draws from the engine's own data instead of translating the console's command lists. It is Hustler's renderer by CoinTosser and contributors, in its AMD version by Macko, brought into this program and changed in some 100 commits. `native/` holds another version of the same renderer; ours is a second copy, and which parts should go over there is one of the questions of this pull request.

**Measured on an RX 6800**, 1920x1088 to 3840x2160, by day, three starts each: 34.4 real fps against 32.6 of this branch's usual renderer and 22.5 of the official 1.1.3, on 28 December (which uses its translating renderer there, because its launcher keeps `native/` closed on RX 6000); 1% low 28.9, 26.5 and 13.3.

## Known faults

- **On 27 December it lost the graphics card six times** (`0x887A0006`): four in 72 automatic starts and twice in play. One way it happens is found and closed since: a program that read a place of a reserved buffer without memory. Whether that was all of it is not proven. Save often. If it happens, send the log.
- Never tried on RX 7000, RX 9000, or any NVIDIA or Intel card.
- **The files `make-native.ps1` makes are newer than the ones all our numbers come from** (those are of 26 to 30 December). Compared on 30 December, program by program: every one of ours beside the pack is the same to the bit, but for one that is now in the pack itself. In the pack, about two thirds of the programs are the same to the bit, and a third have newer code from this source and Vodka Continued 1.1.4. The same command run twice gives the same files to the bit. The newer code was **not flown yet with the native renderer**: this line goes when it was. An earlier remake, on 28 December, was as fast as ours (34.3 against 34.4 fps).
- **The newer files cure something:** in our older pack seven programs of particles that light shines through (`ptfx_PS_Transmission...`: smoke, steam, spray and the like) throw every pixel away, so those are not drawn at all. In the new files they draw.

## Make the shader files, once

**What they are and why you have to make them.** The program we build holds the renderer and a translator, but not the game's shaders: those are only in your copy of the game, in the console's form. The usual renderer translates them while it runs. The native one wants them all translated before: that is the *pack*, about 890 MB. It holds the game's programs, so it is made on your PC from your copy. **Never share or commit it.**

**1. One drive with the usual renderer,** so that the game's shaders are written down: `play\manual.ps1 -Usual` until you stand in the world, or the loop (`loop.ps1 setup -Usual`, then `loop.ps1 noise`). If you have played with the usual renderer of this fork before, this is done.

**2. One command:**

```powershell
cd play
.\make-native.ps1 -Show      # starts nothing: what is there, what is missing
.\make-native.ps1
```

It finds your card (RX 6000: `rdna2`, RX 7000: `rdna3`, RX 9000: `rdna4`), builds the two pack makers, makes the files, compares them with ours and tells `play` about them. 10 to 40 minutes; cut off, it goes on where it stopped. It needs Rust, the Visual C++ build tools and the Windows SDK 10.0.26100 or newer; `-Install` fetches what is missing. No Python.

**Which shaders come from whom?** You do not have to choose; the script takes for each program what was best for us:

| Step | Whose | For which programs | Why |
|---|---|---|---|
| 1 | **Hustler AMD beta 7** (CoinTosser, Macko), in [tools/pack-base](../../tools/pack-base/README.md) | all, as the ground; in the end 52 stay theirs | the only one that can make those that trace rays and look up the triangle they hit |
| 2 | **ours** (`crates/hustler-pack`), with the hand-written ones of `shaders/replace` | all the others, over them | our register work; the same translator as the usual renderer |
| 3 | ours | 14 readers of the lighting's tile list | both makers' programs then read one layout; without it shadows are striped |
| 4 | ours, RX 6000 only | 7 programs that kept registers in memory | none does any more |
| 5 | **after PengVIn** (Panzanella), written anew | 9 light and ray programs | RX 6000: in use, 0.35 ms less of the card. RX 7000 and 9000: **a trial**, made into a folder of its own (`wide-tiles-pengvin`); eight of the nine on RX 7000 (`a53a7977` binds its data in another way there and is left out); the script prints the command that compares the two. Nobody has done it yet. **One proven report gives it to everybody with that card from the start:** [how](../my-way/CONTRIBUTE-BACK.md#you-have-an-rx-7000-or-9000-the-pull-request-we-want-most) |
| 6 | ours | mesh and pixel programs | a third of the draw calls |

Vodka Continued's own `packtool` (in `native/`) only packs and unpacks finished programs; it translates none.

**3. Is it what our PC makes?** The last step says so: `SAME`, `NEARLY` or `NOT THE SAME`, by hashes ([same-pack.ps1](../../scripts/improve/direct/same-pack.ps1)). Put that line into your report. With `NOT THE SAME` your numbers and ours are of two different things.

**4. The first start compiles for your card,** 10 to 60 minutes. **Save your game first.**

**5. Now and then: `.\make-native.ps1 -Missing`.** Some programs show up only in certain places. One that the pack does not have draws nothing; the renderer writes it down, and this adds it. We found 16 that way in three hours of play.

The steps one by one, for other options: [make-pack.ps1](../../scripts/improve/direct/make-pack.ps1). What it does with the programs is in [pack.cs](../../scripts/improve/direct/pack.cs); it took the place of our Python scripts on 30 December and writes the same files to the bit.

Then tell the loop, and `play/config.local.json` as `pack`:

```powershell
.\scripts\improve\loop.ps1 setup -Pack <folder>
.\scripts\improve\loop.ps1 check      # renderer: Radeon native renderer; conditions: as ours
```

To see what it brings on your card, against the usual renderer (this one needs `setup -Usual` before it, so that both sides start from the same base):

```powershell
.\scripts\improve\loop.ps1 ab "usual:" "direct:LARP_DIRECT=1 LARP_PC_RENDER_PACK=... LARP_PC_RENDER_SWAP=... LARP_PC_RUNS_FILE=... LARP_PC_SORT=64"
```

## Switches that turn while the game runs

This renderer reads some switches again during the game, so two settings can be compared in **one** start, lap by lap. That shows differences of 0.3 fps, where separate starts show 1:

```powershell
.\scripts\improve\loop.ps1 laps "sorted:LARP_PC_SORT=64" "as they come:LARP_PC_SORT=0" -Laps 9
```

For that the renderer has to be on in every start: `setup -Pack` does it. The game has to confirm each switch in its log, or the loop stops: twice we had compared a build with itself.
