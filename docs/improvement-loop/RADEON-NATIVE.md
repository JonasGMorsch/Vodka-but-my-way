# The Radeon native renderer

**This is the renderer we play and measure with.** Begin with [OUR-SETUP.md](../my-way/OUR-SETUP.md). **The aim is that it runs for everybody.** "Radeon" is in its name because we tuned it on one, not because it is for Radeon alone. It is still experimental, and the program alone does not start it, because it needs files made from your game (`LARP_DIRECT=1` and the pack below); [play/manual.ps1](../../play/README.md) and `loop.ps1 setup -Pack` do.

It draws from the engine's own data instead of translating the console's command lists. It is Hustler's renderer by CoinTosser and contributors, in its AMD version by Macko, brought into this program and changed in some 100 commits. `native/` holds another version of the same renderer; ours is a second copy, and which parts should go over there is one of the questions of this pull request.

**Measured on an RX 6800**, 1920x1088 to 3840x2160, by day, three starts each: 34.4 real fps against 32.6 of this branch's usual renderer and 22.5 of the official 1.1.3, on 28 December (which uses its translating renderer there, because its launcher keeps `native/` closed on RX 6000); 1% low 28.9, 26.5 and 13.3.

## Which card

The renderer does not ask who made the card, but what it can do: shader model 6.6, mesh shaders, ray tracing out of ordinary programs (DXR 1.1), enhanced barriers, tiled resources tier 2 and **Resizable BAR, switched on in the firmware**. What is missing it names in the log.

| Card | Shader files | Has it run? |
|---|---|---|
| **RX 6000** | in use | **yes**, on our RX 6800, for hours each day |
| **RX 7000, RX 9000** | made, with their own forms | not ours, as far as we know. `native/`, its sister, on two RX 9000 cards, says its README |
| **GeForce RTX 30, 40, 50** | made on our PC on 30 December: 27,848 programs, none asks for more lanes than these cards have | not ours. But the renderer was made for RTX 30 and newer in the first place, and `native/` is played there |
| **Intel Arc A and B** | the same files as for NVIDIA: at most 32 lanes at once | never tried by anybody we know. The most to find out |
| RTX 20 | the card has no official Resizable BAR | the renderer refuses. **Open job:** a way without it |
| RX 5000 and older, GTX | the card lacks mesh shaders, DXR 1.1 or both | **open job,** a large one. Until then the usual renderer |

**On a card without a "yes" you are the first.** Save your game, start with it all the same, and send what happens, above all when it fails: [CONTRIBUTE-BACK.md](../my-way/CONTRIBUTE-BACK.md). Our measured choices (register work, order of the queues) come from one RX 6800: on another maker's card try them one by one with the loop.

## Known faults

- **On 27 December it lost the graphics card six times** (`0x887A0006`): four in 72 automatic starts and twice in play. One way it happens is found and closed since: a program that read a place of a reserved buffer without memory. Whether that was all of it is not proven. Save often. If it happens, send the log.
- Our version was never tried on any card but an RX 6800, as far as we know ([which card](#which-card)).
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

It finds your card (RX 6000: `rdna2`, RX 7000: `rdna3`, RX 9000: `rdna4`, RTX 30 and newer: `nvidia`, Arc: `intel`), builds the two pack makers, makes the files, compares them with ours and tells `play` about them. 10 to 40 minutes; cut off, it goes on where it stopped. It needs Rust, the Visual C++ build tools and the Windows SDK 10.0.26100 or newer; `-Install` fetches what is missing. No Python.

**Which shaders come from whom?** You do not have to choose; the script takes for each program what was best for us:

| Step | Whose | For which programs | Why |
|---|---|---|---|
| 1 | **Hustler AMD beta 7** (CoinTosser, Macko), in [tools/pack-base](../../tools/pack-base/README.md) | all, as the ground; in the end 52 stay theirs | the only one that can make those that trace rays and look up the triangle they hit |
| 2 | **ours** (`crates/hustler-pack`), with the hand-written ones of `shaders/replace` | all the others, over them | our register work; the same translator as the usual renderer |
| 3 | ours | 14 readers of the lighting's tile list | both makers' programs then read one layout; without it shadows are striped |
| 4 | ours, RX 6000 only | 7 programs that kept registers in memory | none does any more |
| 5 | **after PengVIn** (Panzanella), written anew | 9 light and ray programs | RX 6000: in use, 0.35 ms less of the card. RX 7000 and 9000: **a trial**, made into a folder of its own (`wide-tiles-pengvin`); eight of the nine there (`a53a7977` binds its data in another way on them and is left out); the script prints the command that compares the two. Nobody has done it yet. **One proven report gives it to everybody with that card from the start:** [how](../my-way/CONTRIBUTE-BACK.md#you-have-an-rx-7000-or-9000-the-pull-request-we-want-most) |
| 6 | ours | 10 programs: strands of hair, their shadows and blur, the sun's soft shadows | less noise where hair and shadows move, with FSR and XeSS. Looked at on an RX 6800 only. **RX 6000, 7000 and 9000 get all ten. RTX and Arc get five:** the strands and the sun's shadows on the ground; their programs for shadows on hair and for its blur are built in another way and keep their own (the script names them). Made here for each kind of card and signed by the validator, but nobody has run them on another card yet. To go without: delete these files from `wide-tiles` (`soft.txt` lists them) |
| 7 | ours | mesh and pixel programs | a third of the draw calls |

Files made before 31 December: run `.\make-native.ps1` again. It leaves what is there and adds step 6 in a few seconds.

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
