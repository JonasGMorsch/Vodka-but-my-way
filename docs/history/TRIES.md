# PrivateBuildV4 (Vodka 0.7.6 + V4): what we tried

Read this before trying something new, so we don't run in circles.
Source of truth for details: `@WORK@\runners\RUN_LOG.md`. Logs: `logs\v4-manual-<stamp>.log` (+ `-ohm.csv` sensors).
Note: the 0.7.6 log is only written fully when the game closes.

## Setup we compare against

- exe `bin\larp-134.exe` = `larp-134-v076-prio-1216b.exe` (Vodka 0.7.6 + V4, branch `private/vodka076-xefgasync-barrierclamp`, native + fat LTO)
- `run-v4-manual.ps1`: Series S, 5 subrender workers, async compute on, XeFG on its own queue (`LARP_XEFG_QUEUE=own`), in-world pipeline workers 4, DRED `hw`, card times on
- settings.ini: FSR performance, XeSS FG 2x, 60 cap, **taa = 0**

## Settings that matter

| what | result |
|---|---|
| **TAA = 1 on Series S** | **GPU hang (DEVICE_HUNG 0x887A0006) ~10 s into the menu, every time, even after a reboot.** 1 is NOT off: it's a separate TAA mode (`== 1` path). |
| TAA = 0 (real off) on Series S | fine |
| TAA = 2 (game default) on Series S | fine |
| TAA = 1 on Series X | fine |
| Series X instead of S | +36% GPU work per frame, same ~135 W. No gain. |

## Switches tried for GPU idle time

Baseline run A (`020750`, Series S): frame 30 ms median, GPU 89% 3D, 134 W, graphics idle 6.1 ms/frame between lists.

| try | run | result | verdict |
|---|---|---|---|
| Series X + `LARP_SUBMIT_AHEAD=1` + `SEND_AS_PREPARED_MIN_WEIGHT=128` + `LARP_GRAPHICS_PRIORITY=high` | B `030125` | graphics idle grew 5.35 to 7.44 ms/frame, no more GPU use (135 W) | bad / no gain |
| `LARP_SEND_AS_PREPARED=0` (no splitting) + `LARP_COPIES_ON_GRAPHICS=1` | C6 `041038` | heavy spot 19.5 fps (vs ~21), idle 8.9 ms (vs 3.5), GPU 70% / 102 W | **bad** |
| `LARP_COPIES_ON_GRAPHICS=1` alone (new switch, commit `6dc536b`, exe `larp-134-v076-copies-1216c.exe`) | C7 `041338` | 19.5 fps, idle 8.5 ms, GPU 78% / 109 W. Copy waits were only 0.17 ms at that spot anyway. | **bad** |
| Merging back-to-back submissions (code) | not built | worth at most ~0.7 ms/frame (only the plain boundaries), risks hangs on the game's fence values | skipped |
| `SEND_AS_PREPARED_PARTS=6` + `MIN_WEIGHT=64` (thinner splits) | D `042234` | heavy spot 21.7–22.3 fps (vs 19.5–21.5 best mode), steadier; idle 3.1–3.2 ms (vs 3.1–3.4); game thread in ExecuteCommandLists 21.0 ms (vs 22.3); GPU 97.2% / 132 W | **small gain (~+4%), kept on**. Not checked yet in light scenes. |

Lesson: splitting helps (gets work to the GPU early). Removing it, or moving uploads onto graphics, starves the GPU.

## Limits

- **CPU package power: 145 W is the ceiling.** If a switch pushes past it, it's the wrong way: make the work cheaper rather than split it more. The sensor CSV (`-ohm.csv`) now has CPU package power (sampler runs elevated, from 12/16 04:30 on; earlier CSVs read 0).

## The heavy spot (benchmark place)

Load the save, stand at the heavy spot. Best mode (`041917`): **~21 fps, 44–46 ms/frame, ~7,000 draws/frame, GPU 96.5% / 131 W, graphics idle only 3.1–3.9 ms.**
It's **GPU work bound**, not CPU or gaps:
- compute shader `a53a7977fe762268`: 7.3–9.4 ms/frame (2 dispatches, the longest 7.5–13.8 ms). In run A's scenes: median 0.5, p90 2.4, max 8.6 ms. So its cost depends on the scene.
- then one draw pair ~2 ms, six computes 1.2–1.9 ms each, RT structure builds ~1.1 ms.

## Night vs day (run `043028`)

**Night cost = compute shader `a53a7977fe762268`.** Night driving: 10–21 ms/frame (one dispatch up to 30 ms), 15–25 fps. Day at the heavy spot: 1.5 ms, ~26 fps (graphics 35 ms/frame). Every other shader stays about the same. The earlier "heavy spot" runs (~21 fps, a53 7–9 ms) were at dusk/night.
CPU package power at the day spot: **~140 W, close to the 145 W limit**. Night driving: avg 114, max 126 W.
**What it is:** `indirect_light_probes:CS_IrradianceCache_Shade` (shaders.rpf @0xc32ac63): the game's GI irradiance-cache probe shading. 64 threads, wave64 pinned (same as console), ~27,900 DXIL lines, 39 loops (the big ones look like per-light loops), 135 texture samples, 341 buffer loads. Nothing in it looks like slow emulation of ours: it's the game's own cost and grows with the lights on at night.
Levers: F10 GI quality (low = black blinking on RDNA2, so medium is the floor), Lighting quality, Local shadow quality; or later, patch how many probes it updates per frame.
**RGA check (12/16, RGA 2.15, gfx1030):** our host build of this shader uses **256 VGPRs (the maximum) and spills to scratch** (96 B, 68 scratch ops); host ISA 119.5 KB. The console's own build uses **~114 VGPRs, no scratch**, 85.8 KB. So we run it at about **half the waves per SIMD (2 vs 4 wave64)** plus spill traffic: a real translation cost, not the game's. Likely why the GPU is 96% busy at only ~130 W.
Other hot shaders (our VGPRs on gfx1030): ScreenProbes_ActivateRays **256 + 5.6 KB scratch** (ISA 1.16 MB), GatherRaymarchedLocalLightsClassified16 **256 + 2.3 KB scratch**, IrradianceCache_ShadeVerify 159, CS_Primary_ShadeVerify 145, CS_Primary_Shade 145, ShadeAlpha 141, MatMul 90, DepthPyramid1 7.
Console VGPRs (all 26,503 shaders: scratchpad `rga\console_vgprs.tsv`): ActivateRays **49** (ours 256 + spills, ~5x), Gather...Classified16 112 (ours 256 + spills), IrradianceCache_Shade 114 (ours 256 + spills), CS_Primary_Shade 113 (ours 145), ShadeAlpha 112 (ours 141).
Lead (a53a7977, ours vs console instruction counts): v_cndmask 2310 vs 499 (guarded writes lowered as select(guard, new, old), lower.rs ~7867), v_readlane 594 vs 95, s_cbranch 526 vs 369, buffer_load 792 vs 623; image_sample equal (139). The peak-pressure region (ISA ~7280–8140, up to 253 live) is dominated by v_cndmask.
**Translator experiments on a53a7977 (12/16, branch `private/vodka076-regpressure`, offline loop `@WORK@\pgo\regcheck.sh`, ~20 s per try):**
| try | VGPR | scratch | v_cndmask |
|---|---|---|---|
| base | 256 | 96 B | 2310 |
| `LARP_EXP_NOGUARD=1` (drops lane guards: WRONG output, measure only) | **170** | 0 | 1407 |
| `LARP_LANE_RUNS=1` (runs of guarded VALU as one per-lane branch + phis; 1713 of 1740 guarded writes eligible) | 256 | 112 B | 2067 |
So the guards cost ~86 registers, but turning them into branches does not help: the AMD compiler if-converts most of them back (only +72 branches of 190). Also seen: SGPRs at 104/106 with SGPR spills into VGPR lanes (v_writelane 106 vs console 40, v_readlane 594 vs 95). Even with no guards it's 170 vs the console's 114.
How: `tools\rga\rga.exe -s dx12 -c gfx1030 --cs-blob <dxil> --rs-bin <rs.bin> -a <csv> --livereg <txt>`; root signature made with Windows SDK dxc `-T rootsig_1_1` (heap directly indexed + unbounded tables). Console count from `larp-134.exe shader-info --disasm shaders.rpf` (highest v-register used).
Dump: `larp-134.exe translate --list` with `LARP_EMIT_DUMP=<dir>` and `LARP_GAME_DIR` set; disassemble with `dxc -dumpbin`.

## Crashes and stability

- One crash in 14 runs on 12/15 (`v4-manual-20261215-224811`, device removed after 9 min, no DRED then). DRED `hw` is on now.
- 12/16 hangs C1–C5 + T1: all TAA 1 on Series S (see above), not code.

## Not done yet / ideas


- Find what `a53a7977` is (dump it; try F10 quality settings at the heavy spot to see which one moves it).
- PGO build (llvm-tools ready).
- 8 subrender threads + async (needs game patching: 12 context slots).
- PIX: GPU captures need a pixtool launch and too much RAM; timing captures fail in the world.

**12/16 later (branch `private/vodka076-regpressure`, offline only):**
- Offline translate now matches the game on the RX 6800 (`LARP_TRANSLATE_AS=rx6800`). a53 as the game sends it: 256 VGPR + 96 B scratch, 4642 v_cndmask.
- `LARP_LANE_RUNS=2` (nested per-lane branches by guard): **no spill** (0 scratch), still 256 VGPR.
- Optional translator passes (`LARP_SHADER_OPT` bits) are not the cause: turning any off keeps or raises VGPRs.
- Cause found: masked writes join with the register's old value even when the console reused the register for a dead variable, keeping it alive. `LARP_DEAD_OLD=1` (psi-reduction style check) drops only ~80 of ~1660 joins so far: too strict, not checked for correctness.
- Round trip (dxil-spirv -> SPIRV-Cross HLSL -> DXC -O3): 256 VGPR, 0 scratch, ISA 204 KB, 4901 v_cndmask. DXC's optimizer does not remove the joins: they must be removed by meaning (dead old values) or by hand.
- V4 `bin\shader-replace` was missing 14 replacements the repo has; added (6697dff15287e544 GatherRaymarched replacement: 145 VGPR, no spill vs translation 256 + 2288 B). Not yet tested in game.
- Target for 4 waves on RDNA2 wave64: <= 128 VGPR (170 still gives only 2).

**12/16 dead-old fix, round 2 (offline, a53a7977, RX 6800 translate mode):**
| try | VGPR | scratch | ISA |
|---|---|---|---|
| game today | 256 | 96 B | 175 KB |
| `LARP_DEAD_OLD=1` (garbage followed through compute, compares, masks; kills by per-lane dominance) | **219** | **0** | 170 KB |
| + any `LARP_SHADER_PROFILES` profile | 218-227 | 0 | - |
- 974 of ~1660 lane joins dropped. NOT yet checked for correct output: no game use before a correctness test.
- Console-program level (IR): max 113 live values = console's 113 registers, no doubled versions. The rest comes from the DXIL and AMD's compiler.
- DXIL peak: 245 live values = 62 float, 41 int, 22 load results, **63 lane booleans (i1)**, 57 handles. Handles are reloaded cheaply by AMD's compiler (not the problem). The booleans need ~126 SGPRs in wave64 (limit 106): AMD spills scalars into VGPR lanes: **252 v_writelane / 1321 v_readlane vs console 40 / 95**.
- Cause: the lowering rebuilds each lane condition from its compares in every DXIL block (`lowered()`, memo per block), so every compare stays live until its last use; the console keeps a few combined EXEC masks instead.

## 2026-12-16 — correctness test, EXEC-mask guards, ActivateRays (offline, RX 6800 setting)
- Test runner `@WORK@\pgo\dxsim.py` (run with `py -3.11`): runs one 64-lane wave of the DXIL with made-up memory, compares every store.
  - base vs base: same. base vs noguard (known wrong): 56 of 120 runs differ, so the test catches bugs.
  - **base vs dead-old (dead7) on GI a53: 120 of 120 runs the same.** Not a proof, but no difference found.
- `LARP_EXEC_GUARDS=1` (guards reuse the console's EXEC mask, made once): 1429 guards matched, but GI stays 219-223 VGPR, SGPR 103, readlane ~1238. **No gain.**
  - Corrected count: the long-lived booleans at the peak are 23 (not 63; my script counted float selects as booleans). Booleans are not the main cost.
  - At the ISA peak (203 live): 67 v_cndmask results, 36 buffer loads, 21 v_mov. Half of the values were made >686 ISA lines earlier.
- Switching off load passes (WIDE, DOM_LOADS, LOADS, FIXED) with dead-old: all 219. No gain.
- ActivateRays 39f0e9ae: 256 VGPR, 5616 B scratch, ISA 1 MB, 24771 scratch ops. Dead-old drops only 15 writes (no change). LOOP_SHAPE=1: ISA 934 KB, still 5616 B scratch.
  - Cause is different: 4 huge loops (1200-2700 blocks each, `icmp ult .., 4096`). Needs its own approach.

- 12/16 12:44: in-game test started: exe larp-134-v076-deadold-1216d.exe, LARP_DEAD_OLD=a53a7977fe762268 in run-v4-manual.ps1 (+ the 14 new replacements). Result: pending.
- **12/16 in-game A/B, heavy spot, morning (Series S, taa 0):** dead-old ON: GI a53 5.40 ms/frame, card ~38 ms, 24 fps. OFF: a53 1.49 ms/frame, card ~34.9 ms. **Dead-old made the GI shader ~3.6x slower in game** despite 219 VGPR / no spill offline. Cause unknown. Launcher left with dead-old OFF.
- 12/16 cause (likely, unverified): the game's own dead-old GI translation (pulled from cache) compiles to the same code as offline (no static regression). Lowering runs loads in every lane; dropped guards change the ADDRESSES fetched in lanes the console has off (garbage instead of the old, sane value). Fix: `addresses()` in dead_old.rs keeps guards on values that feed memory operands (`LARP_DEAD_OLD_ADDR=0` = old behavior). GI: 602 dropped, 237 VGPR, no spill, sim 12/12 same. In-game A/B pending.
- **12/16 13:4x in-game, dead-old + address rule: WRONG.** Whole image tinted bright red, GI a53 13.8-14.8 ms/frame (off: 1.49), card ~47 ms, 14 fps. Dead-old produces wrong lighting on real data although the simulator (hashed fake memory) matched 12/12 and 120/120: the test does not cover real data. The first dead-old run (5.4 ms) was likely wrong too. Dead-old switched OFF in run-v4-manual.ps1.
- **12/16 15:2x shadow test (diag exe larp-134-v076-shadowdiag-1216f, LARP_SHADOW=a53a7977, every 30th dispatch):** self-check (same translation twice): **SAME 132, DIFFERENT 0** -> the test is sound. Dead-old (+address rule): **DIFFERENT 8, SAME 117**. The 8 are tests 0-7 (frames 4970-5074, right after entering the world), 72k-237k of 13.1 MB differ in the written texture (t1+13); later tests all SAME. So dead-old is wrong only in some situations, and the GI feedback piles the error up (the red). Play exe back (deadaddr-1216e, dead-old off). Tools: bin\shadow_run.ps1, bin\shadow_chain.ps1, crates/larp-gpu/src/shadowtest.rs (diagnostics builds).
- **12/16 17:00-18:00 dead-old bug found:** shadow test with 24 candidates per run (bin\shadow_multi.ps1, LARP_SHADOW_RANGES) named 24 wrong drops of 602, all in one unrolled pattern. Cause: ir::operand_reads lists only VALU sources, so the accumulator of v_fmac/v_mac (d = a*b + d) was not counted as a read; a kept old value added into an accumulator looked overwritten. Fix in dead_old.rs (operand_regs). Offline GI a53: drops 602 -> 144, none of the 24 left; VGPR/scratch: no dead-old 256/96, fixed 256/80, old wrong 237/0 (the no-spill gain came from the wrong drops). Verifying with a shadow run (exe shadowfix-1216j).
- **12/16 18:08 fix verified:** shadow run with the fixed dead-old (144 drops, exe shadowfix-1216j): **SAME 105, DIFFERENT 0**, including the first tests after world entry where the old version differed. Fixed dead-old is correct on real data. Gain is small offline (spill 96 -> 80 on GI a53); in-game speed not measured yet. Play exe back (deadaddr-1216e, dead-old off).
- **12/16 18:15 in world (second Enter fixed in autotest):** fixed dead-old shadow run SAME 142, DIFFERENT 0 (draws ~10k, real world). Pressure report (console terms, fixed dead-old): peak 113 live values = 113 console VGPRs, no extra versions. Our DXIL on gfx1030: 256 VGPR + 80 spill. So the spill is made by the translation/driver (113 -> 336), not by the title's shader. Next: RGA live-register analysis to see what fills the 256.
- **12/16 18:30 RGA live-register report, GI a53 on gfx1030 (fixed dead-old):** avg ~120 live VGPRs (console needs 113), peaks 240-248 in 6 short regions (rows ~9.6k-11.2k of 31k). At the 248 peak: 103 values held >5000 instructions, 110 held 500-5000, only 35 short-lived. Many long-held ones are made at the very start as 0 (v_mov v,0) or select-with-0 (v_cndmask v, 0, x) and used 13k-24k instructions later. Lead: values our translation creates up front (zero/default for registers set only on some paths) that the driver must carry across the whole shader. To confirm in the DXIL next. Files: scratchpad rga/live/*.live, *.isa.
- **12/16 18:45 spill lead:** noguard (all guarded writes plain, wrong, a measuring stick) = 170 VGPR no spill, so guarded-write selects are what push GI past 256. Of 1411 guarded VALU writes the address rule skipped ~1050 before analysis. Fixed dead-old with LARP_DEAD_OLD_ADDR=0: 779 drops, **229 VGPR, 0 spill** offline. The address rule was a speed guess based on the A/B with the wrong dead-old. Queued: shadow check (ADDR=0) + in-world A/B/A/B GI time on shadowfix-1216j via switches (bin\env_run.ps1, logs\perf-ab-1216.log).
