# The Radeon native renderer (RX 6000 and newer)

**This is the renderer we play and measure with.** On a Radeon RX 6000 or newer, begin here: [OUR-SETUP.md](../my-way/OUR-SETUP.md). It is still experimental, and the program alone does not start it, because it needs files made from your game (`LARP_DIRECT=1` and the pack below); [play/manual.ps1](../../play/README.md) and `loop.ps1 setup -Pack` do.

It draws from the engine's own data instead of translating the console's command lists. It is Hustler's renderer by CoinTosser and contributors, in its AMD version by Macko, brought into this program and changed in some 100 commits. `native/` holds another version of the same renderer; ours is a second copy, and which parts should go over there is one of the questions of this pull request.

**Measured on an RX 6800**, 1920x1088 to 3840x2160, by day, three starts each: 34.4 real fps against 32.6 of this branch's usual renderer and 22.5 of the official 1.1.3, on 28 December (which uses its translating renderer there, because its launcher keeps `native/` closed on RX 6000); 1% low 28.9, 26.5 and 13.3.

## Known faults

- **On 27 December it lost the graphics card six times** (`0x887A0006`): four in 72 automatic starts and twice in play. One way it happens is found and closed since: a program that read a place of a reserved buffer without memory. Whether that was all of it is not proven. Save often. If it happens, send the log.
- Never tried on RX 7000, RX 9000, or any NVIDIA or Intel card.
- The files we play with were made on 26 December with the steps below. Files made anew with the script of this branch have all the same programs, about a third of them in a newer translation. Flown four times on 28 December: as fast (34.3 against 34.4 fps), and the same picture side by side, in daylight only. Look at night, rain and water yourself.

## Make the shader files, once

They hold the game's programs, so they are made on your PC from your copy. **Never share or commit them.**

**1. Drive once with the usual renderer.** `loop.ps1 setup -Usual`, then `loop.ps1 noise`, does. The lists of shaders are then in `<results folder>/cache/pipelines`.

**2. Build the two pack makers.** Ours cannot make some 50 programs, most of them for rays; Hustler AMD's can.

```powershell
cargo build --release --locked -p hustler-pack
```

Theirs is the program of the same name in the source of **Hustler AMD beta 7** (GPL-3.0-or-later), built the same way in its own folder. `release/amd/amd-choice.txt` of that source is the `--base-choice` below.

**3. Make the files.** Needs the Windows SDK (10.0.26100 or newer) for Microsoft's shader tools. About 10 minutes on 32 threads.

```powershell
python scripts/improve/direct/make_pack.py --lists <results>/cache/pipelines --card rdna2 --base-maker <theirs>/make-pack.exe --base-choice <theirs>/amd-choice.txt --maker target/release/make-pack.exe --shaders <vodka folder>/shader-replace --out <folder>
```

`--card` sets the translator facts for the whole pack to what the usual renderer publishes on that card (`larp-gpu`, `vendor.rs`): on RDNA 3, helper-at-entry of the five discard programs and the glass kill exclusion, with fast maths off as in the usual renderer. Fast maths and kills-go-on were tuned on RX 6000 and stay on for `--card rdna2` as before; `--amd-fast-fp on|off` and `--kills-go-on <value>` override them. Step 5 runs `join_ps.py` and `ps_reads.py`, so `render.runs`, `render.pixels` and `render.reads` are written.

It prints the switches to set. **All of them are needed:** without `LARP_PC_RENDER_SWAP` shadows on walls and trees are striped, because the two pack makers write one list in two different layouts.

**3b. Nine shorter programs, optional.** `python scripts/improve/direct/ported.py --pack <folder>/render.pack --out <folder>/wide-tiles` puts them into the folder of `LARP_PC_RENDER_SWAP`. It leaves out what your pack binds in another way. What they are and what they bring: [SHADERS.md](../my-way/SHADERS.md#shorter-programs-after-pengvin-30-december).

**4. The first start compiles for your card,** 10 to 60 minutes. Then tell the loop, and `play/config.local.json` as `pack`:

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
