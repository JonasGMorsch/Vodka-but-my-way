# Shaders: make them faster, and find the missing ones

What several weeks on **one card** taught us: an RX 6800 16 GB (RDNA 2), driver 32.0.21045.35002, Windows 11, an 18-core Xeon held at 2.30 GHz for tests. No other card was measured. All dates are of December 2026. "Not measured" means just that.

Read first, not repeated here: [register pressure](../development/shader-register-pressure.md), [the caches](../development/shader-cache.md), [what helped](../improvement-loop/FINDINGS.md), [all switches](../improvement-loop/SWITCHES.md), [the Radeon native renderer](../improvement-loop/RADEON-NATIVE.md).

**The five lessons, if you read nothing else:**
1. Judge a shader by its **time on the card**. Fewer registers were faster in 3 of 26 programs.
2. Prove the same result (bits, then pictures) before you look at fps.
3. A test that picks the best of many forms promises too much. Time the winners again, all together.
4. The largest gains of the last days were not in shader maths. They were work that need not be sent, and waits.
5. Never run a shader compiler of the graphics driver while the game is open. It freezes the game (section 2).

Words used here:

| Word | Meaning |
|---|---|
| program | one shader. Its name is a hash of 16 hex digits, e.g. `a53a7977fe762268` |
| DXIL | the form of a shader that Direct3D 12 takes. The driver compiles it once more, into machine code |
| wave, lane | the card runs 32 or 64 threads (lanes) in step; such a group is a wave |
| register (VGPR) | a place for one value for each lane. Few registers used = more waves fit at once |
| spill | values that found no register and go to the card's memory (scratch) |
| form | another translation of the same program: same result, other code |
| pack | one file with all finished DXIL programs of the native renderer |

## 1. From the game to the card
**The usual renderer** translates each console program when it is needed, or before play: `crates/larp-shader` makes DXIL, the driver makes machine code. Some programs have a hand-written form in `shaders/replace`.

**The Radeon native renderer** (`LARP_DIRECT=1`) translates nothing in play. All programs are made beforehand, on your PC and from your copy of the game, by `make-pack` (`crates/hustler-pack`). It uses the same translator and writes a pack.

| | Usual renderer | Radeon native renderer |
|---|---|---|
| Who translates | `crates/larp-shader`, in the game | `make-pack`, offline |
| Where the DXIL lies | shader cache | `render.pack` |
| Another form of one program | `shaders/replace`, or `LARP_SHADER_PROFILES=<hash>=<profile>` | a folder named by `LARP_PC_RENDER_SWAP` |
| Driver's machine code | pipeline blobs | `<cache>/pipelines/pc`, and the driver's own cache |

[shader-cache.md](../development/shader-cache.md) explains the first renderer's three caches. Two traps:
- **A translator switch changes the key of every program.** The next start compiles for a long time. Do not mix such a switch into another test.
- **AMD's driver has a cache of its own** (`%LOCALAPPDATA%\AMD\DxcCache`). A program it has seen before is ready at once.

Size of the job: 27,822 programs, 896 MB, 3 min 26 s for one run of `make-pack` (12/26). The full recipe with all steps took 12 minutes (12/28). About 101,000 pipelines are then compiled once by the driver.

## 2. Registers and spill
### Count them offline
> **Close the game first.** On 12/28 a count ran at idle priority beside the game, one compiler start after the other. The picture froze for 300 to 520 ms again and again; without it no freeze was over 47 ms. Every start of that compiler opens the graphics driver.

| Way | What it gives | Speed | With the game open? |
|---|---|---|---|
| `scripts/shader-census/census_cs.sh`, `census_ps.sh` | registers and scratch of all translated programs, by Radeon GPU Analyzer's `dx12_backend.exe`. It uses the **installed driver's** compiler | 2,682 compute programs in about 15 min on 36 threads | no |
| `tools/measure/regs.py`, `spill_all.py` | the same for the programs of a **pack**. `spill_all.py` refuses to start beside a game | 0.8 a second | no |
| `tools/frame/spills.sh` (`render/spilled.rs`) | the same through AMD's analyzer interface, in one process | 10 a second | no |
| `tools/measure/spill_cache.py`, then `spill_who.py` | reads the driver's own cache: every pipeline it ever compiled for the game. No driver call | a Rust version read 148,602 pipelines in 4.8 s | **yes** |

Notes:
- `dx12_backend -c <card>` is ignored for DX12. You always get the numbers of the card in your PC.
- RGA took no mesh programs with this driver. Let the game compile them once, then read the driver's cache. `spill_cache.py` looks for the names of **our** cache files; give it yours as its second argument.
- One program can make the compiler ask for more than 150 GB. The census scripts stop a compile at `MEMCAP_GB` (16).
- In a pack, stage 0 is a pixel program **with the quad mask** and stage 2 the usual one. We counted the wrong one for an evening.

**How many waves fit on RDNA 2.** A SIMD has 16 places for waves and 1,024 registers a lane. A wave of 32 takes registers in steps of **16**, a wave of 64 in steps of 8 out of 512 (`regs.py`, 12/26). So 160 registers give 6 waves of 32, and 161 give 5. Our older texts, also the published formula, count in steps of 8 for waves of 32. Wave sums in them (such as 427 to 482) were made with that older rule.

### What we counted
| Date | What | Programs that spill | Bytes | At 256 registers |
|---|---|---|---|---|
| 12/16 | all 2,682 compute programs, before | 52 | 87,712 | 65 |
| 12/17 | loop tails + loop exit | 9 | 2,432 | 2 |
| 12/17 | + join edges | 8 | 1,392 | 1 |
| 12/28 | the pack we play with (`v7k`) | 7 | 1,200 | not noted |
| 12/29 | with the swapped forms | 1 | 16 | not noted |

The last row is a correction: on 12/28 we wrote that all seven were at 0. `1d434307` (trails of decals) still keeps 16 bytes a thread.

On 12/28 none of 7,359 pixel, 3,801 mesh and 610 vertex programs in the driver's cache spilled. Neither did 2,529 other compute programs.

### Cures
Causes and details stand in [shader-register-pressure.md](../development/shader-register-pressure.md). In short, with what is newer than that page:

| Cure | Switch or tool | What it does | Result |
|---|---|---|---|
| Loop tails | `LARP_LOOP_TAILS` | copies a block that is reached from several places in a loop | 85.0 to 61.7 KB of spill in the 65 heaviest |
| Loop exit | `LARP_LOOP_EXIT` | a loop at its limit leaves by its own way out | 85.0 to 2.8 KB alone; with loop tails 256 B |
| Empty edges | `LARP_JOIN_EDGES` | leaves empty blocks out | 256 to 192 B |
| Dead old values | `LARP_DEAD_OLD` | a guarded write no longer keeps an old value nobody reads | light cache `a53a7977`: 256 to 170 registers, later 162 |
| Yes/no values kept in their block | `LARP_CSE_LOCAL=bools` | see below | the largest single gain |
| Profile for one program | `LARP_SHADER_PROFILES` | how far values are shared, moved, or made again. Names: `OptProfile` in `emit/by_hash.rs` | table `profiles_rdna2.rs` |
| Made again far below | `LARP_REMAKE_FAR` | a value held over thousands of lines is worked out again at the end | `a53a7977`: 163 to 153 |
| One row, not seven | `LARP_ONE_ROW` | a light's planes are read one at a time inside the loop | with the row above: 147 |
| OR over a wave by lanes | `LARP_WAVE_OR_LOOP` | the driver's own way needs one register more, and just steps over a limit | `915ed81e`: 145 to 144, 6 to 7 waves |
| 32 lanes for 64 | `LARP_NARROW` | see section 7 | two programs |
| Fewer threads, more work each | `scripts/improve/direct/fewer_threads.py`, `fewer_threads_row.py` | see below | three programs to 0 bytes |
| Hand-made form | `shaders/replace` | written by a person | not always better, see below |

**The yes/no values (12/18, usual renderer).** The translator shared simple yes/no values between blocks. With that, one check of the light cache (`5a51983c7d66607b`) reported failures, and the game worked out far more light than needed. Both forms mean the same and compile cleanly, so we think AMD's compiler makes a mistake there. Night place, standing, 60 s: 24.8 fps and 15.9 ms a frame for the light cache with values shared; **42.1 fps and 0.29 ms** with `LARP_CSE_LOCAL=bools`, now the default on RX 6000.

This was **not** spill. A dear shader may be dear because another one gives it too much work.

**Groups of 1,024 and 512 threads.** The driver keeps a whole group on one compute unit. That leaves 64 registers for 1,024 threads and 128 for 512; no exception among 272 programs. The seven programs left were cured so (`make_pack.py`, step 4, RX 6000 only):
- `b33d65393cc79e79` (768 B) and `eeed82b877b44b5f` (224 B): 256 threads that do four each. Now 0.
- `6832a9da15c2e584` (48 B): profile `AggressiveRemat`, then 512 threads that do two each. Now 0.
- `6b82bc7d22016cb5`: profile `AggressiveRemat`; `bc1eb8310f9259e8`, `ce9bffef35f184db`: `NoFixedRemat`. Now 0.
- `1d434307d981352a`: profile `AggressiveSinkRemat`. Still 16 B, **open**.

We expect no fps from these seven. None was ever among the dear ones.

**Hand-written against translated (12/26).** Of 95 hand-written compute programs, 40 differ from the plain translation. Timed: six were **slower** than the plain form (0.05 ms a frame together), some were clearly better (`0908c3a8` would be 42% slower plain). The six are the list `PLAIN` in `make_pack.py`. Test yours the same way: `tools/measure/hand_or_not.py`.

### Fewer registers was mostly not faster
On 12/26 we gave 26 compute programs more waves and timed them, old and new pack in turn, two laps each. The 115 programs we had not touched moved by 1.0%.

| Program | ms a frame | |
|---|---|---|
| `a53a7977` light cache | 0.755 to 0.591 | -22% |
| `55679a05` culling of trees | 0.072 to 0.040 | -44% |
| `34fb51b8` probes over time | 0.106 to 0.093 | -12% |
| `17af15c4` culling of props | 0.184 to 0.199 | +8%, taken back |
| the other 22 together | 1.11 to 1.11 | nothing |

About 0.21 ms of 23.9 a frame. The 22 wait for memory, not for a free place. AMD says the same in its text "Occupancy explained" (GPUOpen): more waves can even be slower, because they push each other's data out of the caches. The bench of 12/29 (section 3) agrees: most settings that save registers, used for all programs, made the frame 0.02 to 0.11 ms **longer**.

So the order of work is: rank programs by time (`tools/measure/card_rank.py`), ask whether a dear one is really held back by registers, change it, time it, keep it or not. Programs that trace rays are held to 8 waves by 4 KB of group memory for every 32 lanes; fewer registers cannot help them.

## 3. Time a form, and prove it is the same
### Is the result the same?
From cheap to dear. Use at least one from each half.

| Way | Tool | Limits |
|---|---|---|
| Run both forms thread by thread in Python, on made-up buffers | `tools/measure/dxil_run.py <a> <b> <seeds>` | one group at a time. It must reach the changed part: one run reached 130 of 751 blocks and none of the changes. "The same" proved nothing there |
| The same scenes on the card | test `both_forms_write_the_same`, `HUSTLER_SAME=<a>;<b>;<scenes>;<bindings>` (`render/same.rs`) | make the scenes with `dxil_run.py` and `MEM=<file>`. Made-up memory can stop the card |
| Every number of a range | see `prove()` in `scripts/improve/fsr/whole.py` | only for small pieces of maths |
| In the game, both forms on the same input, bytes compared | the "shadow test" of 12/16 to 12/17. **Not in this tree**; described in the [writeup](../history/SHADER-REGISTER-WRITEUP.md) | sees textures only, no buffers |
| Pictures, off against on against off | `tools/frame/shots_pair.py`, `tools/measure/pics_cmp.py` | traffic, clouds and leaves move. Compare "off to on" with "off to off" |

Examples: 337 and 426 scenes on the card for `b33d` and `eeed`, all the same (12/28). The first version of "dead old values" was wrong, and only the game showed it: a red tint.

Fast float maths cannot be checked by bits, because rounding differs. There you need eyes: shaded places, sun on water and glass, thin things against the sky.

### How long does it take?
**Many forms in one start (`LARP_PC_FORMS=<folder>`, `render/forms.rs`).** The folder holds `<hash>.<n>.dxil`, n from 1, with the same bindings as the pack's program. The camera stands still. After each report of times all programs take their next form. So each form is timed against its own program some seconds before and after.

```text
make_forms.py  <forms> <least ms>             all profiles and both wave sizes, for every program timed so far
opt_all.py     <forms> <opt>                  the same programs after Microsoft's optimizer
bench_forms.py <forms> <opt> <bench>          keeps only different ones, numbers them
   start the game: LARP_PC_FORMS=<bench> LARP_PC_RENDER_EVERY=60 LARP_PC_RENDER_TIMES_NAMED=900
   (loop.ps1 also turns the card's clock on, LARP_PC_RENDER_TIMES; without it no times are written)
bench_read.py  <bench> <least gain ms> <run>  each form against the pack's
bench_two.py   make <bench> <new>             the winners, all together: fly again
bench_two.py   read <new> <run>
```

(All in `tools/measure/`. Set the paths at the top of each script first.)

Result of 12/29: 4,926 forms of 389 programs, 124 with a surely faster one. The best 51 promised 0.265 ms. **All together they gave 0.065 ms (+-0.029).** Looked at one by one, 28 held up, for 0.115 ms at best. In six short starts nothing was to be seen: 33.2 fps against 33.1, and the difference between two equal starts was up to 0.24 ms. We ship none of them.

**A switch by turns (`LARP_PC_LIVE=<file>`).** Lines `NAME=number`, read while the game runs. `tools/frame/live-turns.ps1` turns a switch every 6 s; `tools/measure/turns_read.py` compares neighbours in time. In about 33 turns the error is 0.03 to 0.06 ms. This is our best tool. It cannot show the cost of a changed program, only of a switch.

**Two packs in turn.** Fly laps old, new, old, new; read with `tools/measure/pack_lap.py`, which shows the untouched programs beside the changed ones. For a clean new pack use `splice_pack.py`: it takes only the listed programs from the other pack. `make-pack --over` had changed 8 programs nobody asked for.

**Off the game.** FSR: section 4. Small questions ("what does an empty dispatch cost?") as ignored tests in `crates/hustler-pc/src/render/*_cost.rs`. One pass of the usual renderer: [gpu-replay.md](../gpu-replay.md). A general replay of a whole frame with a changed shader: **not made**.

Always finish with a **drive**. Standing by turns shows 0.1 ms; only a drive shows whether it matters.

### What did not work
- **Microsoft's optimizer over finished programs** (`dxopt.py`, 7 lists of passes, 60 dearest): valid, but AMD's machine code got only 0.4 to 0.8% shorter. One exception, `39f0e9ae`: 187 to 94 KB of code, 112 to 93 registers, and just 0.013 ms.
- **Mesh programs that write each value once** (`LARP_MESH_ONCE=1`, off): group memory 12,963 to 1,024 bytes, no gain in two places.
- **Fewer values between mesh and pixel programs:** a bench promised 0.93 ms, the game gave 0 (6.26 against 6.29 ms) and dark patches. The first "gain" of 4 ms was a broken picture. Dropped.
- **Undoing loops by a mark** ("do not unroll"): the machine code had the same size.

## 4. FSR 4.1: 10% faster, the same picture
FSR 4.1.2, 1920x1080 to 3840x2160, off the game, 12/29. The picture is the same **to the last bit** (60 frames).

| | ms |
|---|---|
| as AMD's library does it | 3.93 |
| its textures without the mark "may be drawn into" (`LARP_FSR_PLAIN`, on; `0` = as it was) | 3.80 |
| and 13 of its 30 programs in a faster form (`LARP_FSR_FASTER`, on; `0` = none) | **3.53** |

In the game, standing, three starts each: 33.0 to 33.4 fps, card 29.3 to 28.9 ms.

**Make the faster programs** (16 s, needs the Windows SDK): `python scripts/improve/fsr/faster.py <folder with amd_fidelityfx_upscaler_dx12.dll>`. It reads the programs out of the DLL on **your** PC and writes `faster\<hash>.dxil` beside it. The log then says "13 of its 30 programs". Nothing of AMD's is handed out, and please keep it so. Another version of the library has other programs; those stay as they are.

**The probe.** Test `the_passes_of_an_upscaling` (`render/fidelityfx_passes.rs`) times each pass and takes 6 s. `HUSTLER_FSR=<folder>` names AMD's libraries, `HUSTLER_FSR_OUT` writes out every program, `HUSTLER_FSR_FORMS` runs `<hash>.dxil` from a folder in turns with AMD's own, `HUSTLER_FSR_PICTURE=<file>` keeps the last picture to compare bits. `tools/measure/fsr_passes.sh` and `fsr_ab.sh <folder>` start it and set both switches above to 0, so that the old state is really the old state.

**How it was found.** 28 passes: the first takes 0.6 ms, the last 1.0, the network between them 2.4.
1. We took work out of the last pass, kind by kind. With everything gone but its 12 texture writes it still took 0.97 of 1.00 ms. So it waits for **writes**, not for maths. Half of its logarithms gone: no gain.
2. Why are writes slow? The textures carry the mark "may be drawn into", so the card packs them. FSR never draws into them. Without the mark this pass fell from 1.04 to 0.74 ms. (That was with half floats as the output format. With the format the game uses, the whole gain is the 0.13 ms of the table.)
3. The network runs at the card's full rate. There only fewer instructions help. Its rounding was done in floats; in whole numbers it takes 4 instructions for 9. Tested on 8 million values at every scale: -12% a pass.
4. Waves of 64 for the network: 3 to 5% less time, one pass 22%. The last pass stays at 32.
5. Fixed weights are written into five of the programs.

**What failed:** loops undone in the deep passes (52 to 77 KB of code, but the instruction cache holds 32 KB); one gather in place of nine reads (same bits, 1.02 against 0.96 ms); sharing texels between pixels of the last pass; writing whole blocks once the mark is gone (0.747 against 0.744 ms).

**Limits:** the programs fit 4K output in the performance mode only. Other sizes get the first gain alone. A set for 1440p is not made.

**A hint for other textures:** some of the engine's own carry the same mark without need. `LARP_PC_BOTH_CENSUS=1` lists them; for example 6 of 9 full-size textures of one format are only ever written. What it would bring is not measured.

## 5. Changing programs costs time
### Empty dispatches
Each time the compute program changes, AMD's driver has the **whole code of the new one** fetched, even when there is nothing to do. Bench of 12/29 (`what_an_empty_dispatch_costs`), for one empty dispatch: 0.36 us with 4 KB of DXIL, 0.97 with 30 KB, 2.5 with 73 KB, and 0.09 for the same program again. Behind other running work about half of it is hidden.

The resolve step for rays has 253 programs of 156 KB machine code on average. A frame sends 894 such dispatches; **690 are empty**. The processor cannot know which, because the card writes the numbers of groups.

**`LARP_PC_ASLEEP=2`** (off by default; `1` only watches; `render/asleep.rs`): in the two stretches for reflections, a program without work for 120 frames is not sent. It wakes 3 frames after it gets some, and shows the sky's light until then.
- Standing, 34 turns: card -0.86 ms (+-0.04).
- Driving, 3 laps each: 32.3 to **33.2 fps**, 1% low 27.8 to 29.0, card 178 to 181 W.

The price: about 170 of 498,000 left-out dispatches in the drive would have had work. The river looked the same. **No close look at glass was taken.**

Tried without gain: the same programs one after the other (-0.04 +-0.04 ms), predication, bundles, a direct dispatch of 0 groups.

A sign to look for: the card says 99% but stays well below its power limit (here about 180 of 200 W). Then it is waiting, not working.

### Joined draws and pixel rows
One mesh draw whose size the card reads itself costs an RX 6800 about 600 ns before it draws anything; a direct one 37 ns. The game has thousands, and many are empty.

So neighbouring draws become **one** call. What differs from draw to draw stands in a row of a table. A special form of the program finds its row. These forms lie in files beside the pack:

| File | Holds | Made by |
|---|---|---|
| `<name>.runs` | mesh programs | `join_ms.py`, or `join_ps.py` (makes both) |
| `<name>.pixels` | pixel programs, so that draws with other pixel values can join too | `join_ps.py` |
| `<name>.reads` | which table entries a pixel program reads | `ps_reads.py` |

```powershell
python scripts/improve/direct/join_ps.py  <packs>/render.pack <packs>/render-rows.runs      # 2.5 minutes, writes .pixels too
python scripts/improve/direct/ps_reads.py <packs>/render.pack <packs>/render-rows.reads
```

Then `LARP_PC_RUNS_FILE=<packs>/render-rows.runs`. The three files must have the same name.

**Three traps:**
- **Use the scripts in `scripts/improve/direct`.** `tools/measure/join_ps.py` has the same name but is the older try of 12/27, the way that **lost**.
- `make_pack.py` runs `join_ps.py`, which writes both `.runs` and `.pixels`. An older pack may have a `.runs` from `join_ms.py` and **no `.pixels`**: without that file you silently get about three times the calls. Run `join_ps.py` yourself. The log says how many pixel programs have a form.
- A changed pack needs new files.

| | Before | After |
|---|---|---|
| Mesh programs only (12/27, 4K, by turns of laps) | 31.7 fps | 32.1 fps |
| Pixel rows too: calls a frame, 5,100 draws (12/29, standing) | 3,301 | **939** |
| Pixel rows, card, standing | | -0.30 and -0.25 ms |
| Pixel rows, driving, 3 laps each | 33.2 fps | **33.5 fps** |

**What failed first:** each lane read its own row. That gave 14 to 24 memory reads more in a large material and up to 64 registers for 37. The cure: the pixel program stands in a **loop that takes one draw at a time**. Then all lanes at work read the same place, and constants stay cheap. By AMD's compiler this costs 844 to 857 vector instructions and no new spill.

Depth-only passes keep their usual form: their pixel programs have about 7 instructions, 17 with the loop, and that lost 0.2 to 0.3 ms. Left out: programs that write buffers. 7,682 of 8,547 pixel programs have a form.
`LARP_PC_SORT=64` puts joined draws with the same pipeline together: +0.55 fps (12/27). `LARP_PC_RUNS=0` and `LARP_PC_RUNS_PIXELS=0` turn joining off while the game runs.

## 6. Packs
### The file in short
`HUSTLER2`, the number of programs, then one row of 56 bytes for each: hash, stage, form, sizes, place in the file, marks. Behind the rows: binding data (what the program reads and writes) and the DXIL. The full text is at the top of `crates/hustler-pc/src/render/pack.rs`.
- Stage: 0 pixel with quad mask, 1 vertex, 2 pixel, 3 compute, 4 mesh.
- Form: 0 usual, 2 fitted to one partner (mesh with pixel).
- `<pack name>.pipelines` beside it is the list of pipelines to compile before play.

How to make one: `play\make-native.ps1` ([RADEON-NATIVE.md](../improvement-loop/RADEON-NATIVE.md)). It uses **two** pack makers. Ours refuses some 50 programs, most of which trace rays. Without the other maker's file under it these are simply missing.

### Try one program: swap folders
`LARP_PC_RENDER_SWAP=<folder>` puts files of a folder in the place of the pack's programs: `<hash>.<stage>.dxil`, for example `<hash>.compute.dxil`. If the new form reads other things, `<hash>.<stage>.bindings` must lie beside it. The pack stays untouched. To make some:

```powershell
$env:LARP_AMD_FAST_FP='1'; $env:LARP_KILLS_GO_ON='all'; $env:LARP_SHADER_PROFILES='*=AggressiveRemat'
make-pack --card rdna2 --over <packs>/render.pack --choice <list.txt> --wave 64 --without depth_of_field,vignette --apart <swap> <lists>/created-shaders.bin <work>/unused.pack
Remove-Item Env:LARP_SHADER_PROFILES     # else the next pack you make has it too
```

`<list.txt>` has a line `<hash> <stage>` for each program. There is only one swap folder at a time, and the pack needs one already (next point): **copy into that folder**, do not replace it.

### Shorter programs after PengVIn (30 December)
[PengVIn](https://git.gtahub.st/Panzanella/PengVIn) (Linux, GPL-3.0-or-later) has some of the title's light and ray programs written by hand. Its Linux driver takes the console's machine code nearly as it is; AMD's Windows driver takes DXIL only, so its files cannot be used here. Their **shape** can: nine programs are written anew in HLSL for our bindings, in `scripts/improve/direct/ported/`. We took the full forms only, never the ones of its "fast lighting", which cut rays short.

```powershell
python scripts/improve/direct/ported.py --pack <packs>/render.pack --out <the swap folder>
```

| Program | before | after | code of the card, before and after |
|---|---|---|---|
| `a53a7977` light cache, shading | 0.305 ms | **0.168** | 269 KB, 103 KB |
| `f22a76fc` rays of the screen's probes | 0.372 | **0.324** | |
| `2809db6c` places for the rays' bins | 0.071 | **0.029** | 8 KB, 12 KB |
| `2fe07814` shading of what a ray hits | 0.135 | **0.098** | 260 KB, 106 KB |
| `5a51983c` light cache, second look | 0.142 | **0.110** | 245 KB, 104 KB |
| `6d7fe774` rays of reflections | 0.406 | **0.383** | 62 KB, 28 KB |
| `940c2635` last step of the light (skin, leaves) | 0.177 | **0.160** | 23 KB, 13 KB |
| `b1317a69` sorting the jobs of a table | 0.099 | **0.087** | 3 KB, 6 KB |
| `f607780a` is the sun seen from a probe | 0.053 | 0.052 | 8 KB, 7 KB |

RX 6800, by day, two laps each side by turns, timed by program. **Together 0.35 ms less by program, 0.13 ms less for the card's whole frame, and no fps we could measure** (34.9 against 35.0): some of them ran beside other work already. Most of the gain came with shorter code, not with fewer registers.

**Is it the same picture?** Off the card both forms ran in a simulator on made-up data: reflections, ray bins and the sun's rays came out the same to the bit, the light programs but for rounding, and in five of 880 scenes they differ more (three of them where the made-up fog was infinite). In the game, three places by day and by night, about 50 pictures each side: the pairs differ less than our own pictures do among themselves, no white or black spots. Not looked at: rain, sea, indoors, fog.
Nothing to gain: `2dc364df` and `34fb51b8` (our forms do the same work already) and the clouds.

### One layout for all: striped shadows
The lighting writes a list of screen tiles, and 14 programs that trace rays read it. Our writer packs a tile's place in a newer way (column in 9 bits, for wide screens). The 14 readers came from the other pack maker with the old way (8 bits). They read every row number doubled. Result: all 9,658 entries lay in even rows, and **shadows on walls and trees were cut into stripes** (12/28).

`scripts/improve/direct/widen_tiles.py <pack> <folder>` changes three instructions in each reader. `make_pack.py` does it as step 3. We saw no cost: 34.3 against 34.1 fps, the same card time (2 and 3 laps).

**The rule:** programs that share a buffer must be renewed together, or not at all.

A warning about a cure that is none: dark squares on sunny ground were blamed on two programs (`2f03a2df10503cef`, `9991e29feaa26e3e`). Making them without promoted bindings gave dark bands over walls in this renderer. The cause is open.

### Missing programs: find them and add them
A program that is not in the pack draws **nothing**: a decal, a blur, a person in a depth pass. The renderer notes it (`render/met.rs`):
- `<cache>/pipelines/pc/programs-wanted.bin`: programs the pack does not have, as the console has them;
- `<cache>/pipelines/pc/created.bin`: pipelines that stand in no list yet.

`<cache>` is `LARP_DIRECT_CACHE`, or the folder `direct` in the program's cache. The log says "the pack does not have program ..." and "a pipeline that will not draw".

**Look at `programs-wanted.bin` after every long session.** On 12/28 we knew that things were missing and not which; a day later we found them in this file.

**In short: `play\make-native.ps1 -Missing`.** By hand:
1. **Close the game.**
2. Copy both files under the names `make-pack` knows:

   ```powershell
   mkdir <work>/missing/in
   copy <cache>/pipelines/pc/created.bin         <work>/missing/in/created-pipelines.bin
   copy <cache>/pipelines/pc/programs-wanted.bin <work>/missing/in/created-shaders.bin
   ```

3. Translate them **with the same settings as your pack** (`rdna2`, or your card's name):

   ```powershell
   $env:LARP_AMD_FAST_FP='1'; $env:LARP_KILLS_GO_ON='all'
   target/release/make-pack.exe --card rdna2 --without depth_of_field,vignette <work>/missing/in <work>/missing/small.pack
   ```

   "Its container is not in the file" is fine: those pipelines also name programs your pack already has. "Not translated" is not: such a program needs the other pack maker.
4. Look, then write a **new** pack in the same folder as the old one:

   ```powershell
   python tools/packs/add_programs.py <packs>/render.pack <work>/missing/small.pack <packs>/render2.pack --dry
   python tools/packs/add_programs.py <packs>/render.pack <work>/missing/small.pack <packs>/render2.pack
   ```

   It only reads the old pack, checks every program byte for byte, and refuses to write over a file. It needs about 900 MB. It links the old `.pipelines` file beside the new pack, so both must be on one drive.
5. Set `LARP_PC_RENDER_PACK=<packs>/render2.pack`. The swap folder and the `.runs` file can stay: a new mesh program without a joined form draws as a call of its own. To give it one, run `join_ps.py` and `ps_reads.py` on the new pack.
6. Start. The first start compiles the new pipelines. Go to the place where something was missing and **look**.

**Our result of 12/29:** 16 programs, 23 rows, and all could be translated. The pack grew from 27,834 to 27,857 rows. What they draw, by name:
- decals on moving things (`PS_Decal_Dynamic_EntityMask` and its mesh program) and on people's clothes (`PS_DeferredPedTextured_AlphaClip_Decal_Tint`);
- where water is cut off (`PS_WaterClip`), and characters in depth passes (three of `MSNC_VS_TransformSkinD_PositionOnly`);
- a blur with a mask (`PS_BlurMask`, `PS_Downsample`, `PS_UpsampleWithMask`, `PS_TexturedUnlit` and their partners).

In which places each was missing was not written down. **Share the hashes, not the files.** If you find others, open an issue with hash, stage and place. Everybody can then make them from their own copy.

## 7. Wave size, half precision, fast maths, other cards
**Waves of 32 or 64.** Many of the console's compute programs are made for 64 lanes, and an RX 6800 can do both. **Neither is better in general.**

| Program | Tried | Result |
|---|---|---|
| `a53a7977` | 32, together with the two register cures | 0.755 to 0.591 ms, kept |
| `55679a05` | 32 | 0.072 to 0.040 ms, kept |
| `17af15c4` | 32 (512 lanes at once for 384) | 0.184 to 0.199 ms, taken back |
| `1d434307` | 32 (`NoFixedRemat`) | 0 bytes of spill for 16; not timed, no picture yet |
| FSR's network | 64 | 3 to 5% faster, one pass 22%; the last pass stays at 32 |

Tools: `LARP_NARROW` for programs named by hash, `make-pack --wave 32` for all, `make_forms.py` for both. A program that shares data within a wave may depend on its size: compare results.

**Half precision.** The console uses 16-bit floats a lot. We work them out in 32 bits and round exactly as the console does. `LARP_F16_NATIVE` (on by default) does the rounding in 19 to 24 operations in place of 43, with the same bits. With fast maths on it is one operation. What either gives in ms: not measured. Real 16-bit registers, which would save space: **not tried by us**. A pull request of an earlier project named +7.6% on an RTX 4090; we did not check it.

**Fast float maths (`LARP_AMD_FAST_FP`)**, on for RX 6000. It changes rounding and how "not a number" is treated.
- 12/17, usual renderer, heavy place at dusk, standing: 32.6 to 34.7 fps; 29% fewer instructions in the 65 heaviest programs.
- 12/26, native renderer: exact maths in all compute programs costs **1.7 ms a frame** (6.82 to 8.50 ms over 125 programs).
- Looked at in play: no fault seen. The author of another list keeps some programs exact, because they carry a result from frame to frame. A list of only those is not made. The word `exact` behind a line of a `--choice` list does it for one program.

**Other cards.** Nothing below was run by us.

| Card | What exists | What is unknown |
|---|---|---|
| RX 7000 (RDNA 3) | a pack was made whole on 12/27: 27,838 programs, 0 failed. It has never drawn a picture | everything in the game. More registers a SIMD on the larger cards, so spill should matter less. Loop tails, loop exit, profiles and narrow programs are off there. Packs made since 12/30 use the card's usual-translator facts (helper-at-entry of the five discard programs, the glass kill exclusion) and the usual renderer's fast maths: off on RDNA 3 (`--amd-fast-fp on` asks for it; packs before had it on and `LARP_KILLS_GO_ON=all`) |
| RX 9000 (RDNA 4) | `--card rdna4`; fast maths already on | all the rest, and FSR's faster programs |
| Other RX 6000 | the same register rules, so the counts should hold | fps, cards with 8 GB |
| NVIDIA | `--card nvidia` in `make-pack`; our register work is off there | whether empty dispatches and draw calls cost anything there; RGA does not help, use Nsight |
| Intel | nothing | everything |

If you have one: first repeat the two small benches (`what_an_empty_dispatch_costs`, and `draws_cost.rs`). They take minutes and say whether section 5 is worth anything for you.

## 8. Tools, and what never to publish
| Tool | What for | Where | Licence |
|---|---|---|---|
| Radeon GPU Analyzer (RGA) 2.x | registers, scratch, machine code (`dx12_backend.exe`, `llvm-readobj`, `llvm-objdump`) | GPUOpen | its analyzer header says MIT |
| Windows SDK, 10.0.26100 or newer | `dxc.exe`, `dxcompiler.dll`, `dxil.dll`: text of a DXIL program, assembler, validator, optimizer | Microsoft | see Microsoft |
| `dxasm.py`, `fsr/tools.py`, `dxopt.py` | the same from Python: take a program apart, change it, sign it | this repository | GPL-3.0-or-later |
| `make-pack` (ours) | packs, small packs, swap folders | `cargo build --release --locked -p hustler-pack` | GPL-3.0-or-later |
| `make-pack` (Hustler AMD beta 7) | the 50 programs ours refuses | see RADEON-NATIVE.md | GPL-3.0-or-later |
| PIX | captures and counters | Microsoft | see Microsoft |

Scripts by job, all in `tools/measure/` unless noted:
- What costs what: `card_rank.py`, `pack_lap.py`, `turns_read.py`.
- Registers and spill: `regs.py`, `spill_all.py`, `spill_cache.py`, `spill_who.py`, `sweep_regs.py`, `ps_profiles.py`.
- Change a program's text: `one_row.py`, `less_waiting.py`, `dxopt.py`; `fewer_threads*.py` in `scripts/improve/direct/`.
- Same result: `dxil_run.py`, `dxsim_set.py`. Packs: `splice_pack.py`, `tools/packs/add_programs.py`, all of `scripts/improve/direct/`.

`regs.py` exists twice: the one in `tools/measure/` compiles with the driver, the one in `scripts/improve/direct/` only reads packs. Many scripts have fixed paths at the top. Set yours before the first run.

Two warnings:
- **AMD's streamed hardware counters** (GPUPerfAPI): begun in one command list and ended in another they lost the card. In the same minute as a repeat outside the game the whole PC went down (12/29). Cause not proven. Do not do it. Use timestamps and turns.
- PIX captures of the older renderer needed over 64 GB of RAM (12/11). With the native one not tried as of 12/26.

**Never publish, attach or commit:**
- packs, `.runs`, `.pixels`, swap folders: they hold the game's programs;
- `created-shaders.bin`, `programs-wanted.bin`, dumps by `LARP_EMIT_DUMP` or `HUSTLER_FSR_OUT`;
- text or machine code of a game shader, not even "just a few lines" in an issue;
- AMD's FSR programs, also the faster forms.

Fine: hashes, names of programs, register counts, times, and scripts that change a program on the user's own PC.

## 9. Open ideas
Every gain here is an **estimate or unknown**. None was measured.

| Idea | Why | Expected |
|---|---|---|
| FSR's faster programs for 1440p output and other modes | made for 4K performance only | about the same share as at 4K; a guess |
| Engine textures without the needless mark "may be drawn into" | it cured FSR's last pass | unknown. The census switch is there |
| Empty resolves for probes and bounce light (63 MB of code, 95 of 253 with work) | left alone so far, as they hide behind other work | small: leaving 153 always empty programs out everywhere gave -1.2 ms, and we have -0.86 of it |
| Smaller machine code for the resolve programs | the cost follows the size, 156 KB each | unknown; "do not unroll" changed nothing |
| `1d434307` with 32 lanes | the last 16 bytes of spill | next to nothing, but quick |
| A list of programs that need exact maths | some keep a result over frames | picture safety; the cost has to stay far under 1.7 ms |
| Real 16-bit values | the console has them, RX 6000 too | unknown |
| 32 lanes on RX 7000 | that card can pair some instructions of 64-lane waves, so our choice may be wrong there | unknown, in either direction |
| Microsoft's "Work Lists" for Direct3D 12 | its draft describes just the problem of empty dispatches | not to be had yet; a preview is named for 2027 |

**Not next steps, although they look like it:** the 28 "winning" forms (timed and flown, nothing to see), more waves for their own sake, `LARP_MESH_ONCE` on an RX 6800.

Report a try with: card, driver, hash and stage, old and new time, number of laps or turns, how you proved the same result, and what failed. A clean "no gain" helps too: it saves the next person a day.
