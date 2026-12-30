# Translated shaders on RDNA2: register pressure, spill and occupancy

Working writeup for the PR (larpcity/larp, base `release/amd-v1.3.0`; the work lives on branch
`private/vodka076-regpressure` in `@WORK@\runners\larp-134v4`). Raw logs: `UPSTREAM-FINDINGS.md`,
`TRIES.md`, `@WORK@\runners\RUN_LOG.md`. Card: RX 6800 (gfx1030), Adrenalin driver compiler.

## 1. The problem

The game's heaviest compute shaders run on the console with modest register counts. Our translations of
the *same* console machine code, compiled again by the PC driver, came out at the 256-VGPR ceiling and
spilled to scratch memory:

| shader | console VGPRs | ours (before) |
|---|---|---|
| ScreenProbes_ActivateRays `39f0e9ae` | 49 | 256 + 5.6 KB scratch |
| GatherRaymarchedLocalLightsClassified16 `6697dff1` (32 variants) | 112 | 256 + 2.3 KB |
| IrradianceCache_Shade `a53a7977` (GI) | 114 | 256 + 96 B |

At 256 VGPRs only 4 wave32 waves fit per SIMD (2 wave64), and every spill is a round trip to memory.
The GI shader alone cost 7-14 ms a frame at night. Whole-game census before the work: **52 of 2,682
compute shaders spilled, 87.7 KB in total, 65 sat at 256.**

## 2. How we measured (all headless, reproducible)

- **Offline compile with the installed driver.** RGA's `dx12_backend.exe --comp-dxbc <dxil> --rs-bin <rs> -b <elf>`
  compiles a DXIL blob through the real Adrenalin compiler without the game; `llvm-readobj --notes` gives
  VGPR / SGPR / scratch per shader, `llvm-objdump -d --mcpu=gfx1030` the ISA. The translator dumps its DXIL
  with `vodka.exe translate --list` + `LARP_EMIT_DUMP`. A whole-game census (2,682 compute shaders) is
  ~15 min at 36 threads (`pgo\census_fast.sh`, `pgo\regfast.sh`).
- **Pixel shaders** need a full pipeline: `pgo\psgen.py` reads the pixel shader's input signature and
  writes a pass-through vertex shader whose outputs sit in exactly the registers/components the pixel
  shader reads (padding where a register starts past `x`), plus a PSO description; with a wide
  root signature (`rsg.bin`: every space 0-7 as unbounded tables) any translated pixel shader compiles.
- Note: RGA's `--offline` compiler (no driver) has **no gfx1030 target**; RDNA2 numbers need the driver.
  `dx12_backend -c <asic>` is ignored for DX12 (it always compiles for the installed card).
- **Correctness in the running game: the shadow test** (diagnostics build, `LARP_SHADOW`, `crates/larp-gpu/src/shadowtest.rs`).
  At every Nth dispatch of a watched program the candidate translation runs first on the same bound
  tables, its output textures are copied out, then the title's own translation runs and its outputs are
  copied; the two are compared byte for byte (`shadow: SAME/DIFFERENT`). Modes: `self` (the same
  translation twice: tells non-deterministic / accumulating outputs apart), `loops` (candidate with the
  loop passes, optional `LARP_SHADOW_JOIN_EDGES`, `LARP_SHADOW_PROFILES`). It cannot compare programs that
  write only buffers (append/atomics would double), nor outputs a program accumulates into.
- **GPU time in game:** `LARP_CARD_TIMES` (per-frame graphics/compute queue time, per program, and the
  gaps between command lists by cause), sensor CSV (`ohm_snap.ps1`: GPU power/clock/load, CPU package).

## 3. Root causes (in the driver's compiler, triggered by how translated code looks)

1. **Tail-merged joins inside loops.** Console code jumps freely; a block reached from several places
   inside a loop becomes, after AMD's StructurizeCFG, a path-id state machine with extra loop-carried
   per-lane values (and the values live on every path stay live across the whole loop).
2. **Loop-limit exits through a shared abort block.** Our translator caps every console loop
   (`LOOP_LIMIT`) and, when hit, jumps to one `ret` block shared by all loops. Those edges make the
   structurizer wrap whole loop bodies in divergent EXEC regions.
3. **Empty edge blocks.** The lowering gives every forward edge into a join its own block; most stay
   empty. A loop whose exits lead to one join then has one empty exit block per exit, which the AMD
   compiler joins behind per-lane flags (CS 8cb27ccf 144 -> 72 VGPRs in upstream's measurement).
4. **Descriptors and CSE/hoisting.** Heap-indexed descriptors (8 SGPRs per texture) hoisted and kept
   alive, plus cross-block CSE/LICM that lengthen live ranges; ActivateRays sits at 102 of ~104 SGPRs, so
   uniform values overflow into VGPRs (forcing more values uniform, e.g. WaveReadLaneFirst on scalar phis,
   makes it *worse*: 192 -> 2,832 B spill).
5. **Dead stores the console keeps** (GI): guarded writes lowered as `select(guard, new, old)` keep the old
   value alive; removing provably dead old values (`LARP_DEAD_OLD`) took GI from 256 to 170.

## 4. Fixes (all switches, per-shader lists where it matters)

| switch | what | source |
|---|---|---|
| `LARP_LOOP_TAILS` | duplicate side-entered join tails inside natural loops into each predecessor (growth cap +25%, all-or-nothing) | vodka-rdna PR 196 (`tails.rs`, copied) |
| `LARP_LOOP_EXIT` | a latch that hits the loop limit leaves through the loop's natural exit, not the shared abort block | vodka-rdna PR 159 part 3 (ported by hand) |
| `LARP_JOIN_EDGES` | leave empty edge blocks out (`skip_empty_edges`) | upstream larp ca64b8f7 via vodka-rdna PR 164 |
| `LARP_DEAD_OLD=<hashes>` | drop provably dead old values of guarded writes | ours |
| `LARP_SHADER_PROFILES=@file` | per-shader CSE/hoist/remat profile (existing upstream feature, from Whiskey); list picked by census | ours (selection) |

Semantics: tails and join-edges move no instruction; loop-exit changes only what a lane does *after*
hitting the iteration cap (leaves the loop instead of ending the invocation), which normal frames never
reach. Profiles are DXIL-level CSE/sink/remat variants.

## 5. Results

Offline, RX 6800 driver, whole game (compute):

| | spilling shaders | total spill | at 256 VGPR |
|---|---|---|---|
| before | 52 | 87,712 B | 65 |
| tails + exit | 9 | 2,432 B | 2 |
| + join + dead-old | 8 | 1,392 B | 1 |

65 heaviest, by step: base 85.0 KB -> tails 61.7 KB -> exit alone 2.8 KB -> tails+exit 256 B -> +join 192 B.
Per shader with everything: light raymarch 145 -> 128 VGPR (6 -> 8 waves), GI 170 VGPR / 0 B, ActivateRays
256 / 192 B. Profiles: 69 shaders gain waves (sum of waves/SIMD over the 65 heaviest 427 -> 482).
Pixel shaders (3,400 of 12,000 incl. the 2,500 largest): none spill.

In game (shadow test): GI 1,575/1,575 SAME with join; profile lists 24,078 + 7,599 SAME; every shader
with any difference was left out of the list (5), as were shaders never seen at the test spot.

Play (same city area, 12/16 1216k vs 12/17 1217g): fps median 27.2 -> 36.6, 10th percentile 20.9 -> 29.1;
GPU power median 152 -> 121 W. The GPU now finishes its work sooner and idles in the gaps between
command lists (7.2 of 14.8 ms of graphics-queue time per frame): see section 7.
Heavy spot, same save, one exe, env only (section 6c): 28.0 -> 32.3 (register work) -> 34.7 fps (+ fast math).

## 6. Is this specific to this game? Which GPUs gain?

**The technique is generic; the per-shader lists are not.**

What carries over to any recompiler that turns console GPU machine code (unstructured jumps, scalar
registers, exec masks) into DXIL or SPIR-V for a PC driver:
- *Control-flow shape fixes* (loop tails, natural-exit loop limits, empty edge blocks). Translated code
  has tail-merged joins, multi-exit loops and loop-limit escapes that hand-written HLSL rarely has; the
  driver compilers turn those into per-lane state machines and long live ranges. Fixing the shape of
  the IR before the driver sees it is independent of the title and of the console ISA's details.
- *Dead guarded writes* (`select(guard, new, old)` keeping `old` alive): any translator that models
  exec-masked writes as selects has this.
- *Float-math defaults:* exact-emulation of console min/max/legacy multiply costs ~30 % of the
  instructions in heavy shaders here; check what the strict mode buys before making it a default.
- *Per-shader optimizer choice by measurement* (compile every variant with the real driver, keep the
  one with the most waves / least spill, verify in game).
- *The method:* offline census with the installed driver (`dx12_backend`), generated pass-through
  vertex shaders for pixel shaders, and shadow execution with byte comparison in the running game.
  None of it reads a title-specific value; it works for any D3D12 translation layer.

What does *not* carry over as-is:
- The profile lists (`profile-picks-*.txt`) are per shader *and* per GPU generation: register limits,
  wave sizes and the driver compiler differ. Re-run the sweep on each architecture.
- Fast math: verified visually on RX 6800 only (no artifacts seen, one session); vodka-rdna already
  ships it on RDNA 4.

By GPU family (expected, only RDNA 2 measured here):
- **RDNA 2 (RX 6000):** same register file and compiler target as the RX 6800 (gfx103x): the same
  register counts and wave gains apply to the whole family.
- **RDNA 3 (RX 7000):** the control-flow fixes come from vodka-rdna, which validated them on RDNA 3.
  RX 7900/7800/7700 have a 50 % larger register file per SIMD, so 256-VGPR shaders already get more
  waves there; spill (at the 256 cap) is the same problem. Profile picks need their own sweep.
- **RDNA 4 (RX 9000):** fast math already on in vodka-rdna; the rest as RDNA 3, unmeasured.
- **NVIDIA / Intel:** the shape fixes should help any compiler that structurizes control flow; not
  measured. Upstream larp's profiles were built with NVIDIA in mind.

## 6a. How to reproduce / continue (for anyone picking this up)

1. Dump the translated DXIL of every shader (`larp-134.exe translate --list` with `LARP_EMIT_DUMP`).
2. Compile each blob with the installed driver: compute via `dx12_backend --comp-dxbc <dxil> --rs-bin
   rs.bin`, pixel via `pgo/psgen.py` (writes a matching pass-through VS and PSO) + `dx12_backend
   --vert-dxbc --pixel-dxbc --pso`. Read VGPR/SGPR/scratch with `llvm-readobj --notes`. Scripts:
   `pgo/regfast.sh`, `pgo/census_ps.sh`. Run ~36 in parallel; cap each compile's memory (some
   translator settings make the driver compiler grow past 150 GB).
3. Rank by *game cost* (`LARP_CARD_TIMES` "the card's time by what ran"), not by register count alone:
   here the 7 remaining small spillers cost nothing, ActivateRays costs ms at night.
4. For a heavy shader, read the driver ISA and the live-register report (`rga --livereg`) at the peak
   and trace the values back to the translator's IR (this is how dead-old and the loop issues were found).
5. Change one translator switch or profile at a time, re-run the census, keep only wave/spill gains.
6. Verify in game with the shadow test (`LARP_SHADOW`, `bin/shadow_run.ps1`): candidate vs current,
   byte compare per output. Run a `self` pass first to find outputs that accumulate (they always differ).
   Leave out every shader with any difference; buffer-only shaders cannot be checked this way.
7. Measure in game at a fixed spot from a save, no input, nothing else running (offline compiles take
   CPU package power from the game thread).

## 6b. 12/17 afternoon checks

- **Submission switches, automated A/B** (`bin\ab_run.ps1`, warm cache, spawn spot, last 150 s of each run;
  `pgo\ab_stats.py`): base 37.0 / 35.9 fps (start / end of batch), `SUBMIT_AHEAD` 35.1, `PARTS=3` 37.0,
  `PARTS=12` 36.1, no splitting 32.2. GPU 94-96 % load, 2.2 GHz, 137-140 W, gaps 3.0-3.4 ms/frame in all.
  The current setting (`PARTS=6`, `MIN_WEIGHT=64`) stays.
- **The 7 small spillers** (particles, decal hit detection, triangle clip) are 1024-thread groups: the
  group must fit one CU, which caps them at 64 VGPRs (console: 32-63). None appears in the game's heaviest
  work list; spill there costs nothing measurable. Profiles and `LARP_AMD_FAST_FP` don't remove it.
- **Pass sweep** (`LARP_SHADER_OPT` minus one pass): `be14e72d` 238 -> 186 VGPR with the guard pass (2048)
  off (4 -> 5 waves); ActivateRays 192 -> 144 B with fixed-buffer load reuse (64) off; others neutral or
  worse. A per-shader pass mask would need new code (no such switch today).
- **The 12 profiles last night's sweep skipped** (nofixed, rematonly, the sink/remat and wide-load
  variants), on the 65 heaviest: ActivateRays `rematonly` 192 -> 48 B; `be14e72d` `balancedsinkremat`
  238 -> 170 VGPR (4 -> 5 waves); 5cf00dc3, 8bbcbda6, 776d835d, bc6ca78d, 8a7b6807 one wave more each
  (`balancedsinkremat`). In-world shadow check of these 7 (log `v4-manual-20261217-143800`): 776d835d
  810/810 SAME, 8a7b6807 3,770/3,770 SAME (kept: `bin\profile-picks-1217-verified2.txt`, 71 shaders);
  5cf00dc3, 8bbcbda6, bc6ca78d DIFFERENT on outputs t1+11..14 (left out); ActivateRays (buffers only) and
  be14e72d (not dispatched at the spot) could not be compared.
- **Fast float math on AMD.** Off by default on Radeon since larp v0.7.1, from vodka-rdna 91aa79c: black
  patches on RX 6000/7000 were *suspected* to be NaN/Inf from fast math in indirect light; the linked
  issues (#22, #23, #38) never A/B'd it, #23 turned out to be a missing shadow pass, and the one clean A/B
  (#58, RX 9060 XT) showed the opposite (off caused dark squares; vodka-rdna PR 76 re-enabled it on RDNA 4).
  Offline on the 65 heaviest (RX 6800): `LARP_AMD_FAST_FP=1` cuts instructions 769k -> 545k (-29 %), the
  light-gather family -36..38 %; ActivateRays spill 192 -> 128 B; 24 shaders go 128 -> 129-143 VGPR (one wave
  fewer; their profiles were picked with fast math off). Byte-exact shadow compare can't judge it (rounding
  differs), so it needs a visual check in game: shaded areas, sun reflections on water/glass, sky edges.
  First visual check (user, 12/17, one session in the heavy area, GI medium+): no artifacts seen.
  Profiles re-picked with fast math on (all 21 profiles on the 64 heaviest): 22 shaders gain a wave
  (GI a53a7977 170 -> 162 VGPR, 5 -> 6 waves; light-gather family back to <= 128, 7 -> 8 waves). In-world
  shadow check: 39,681 SAME / 0 DIFFERENT over 20 of them (2 not dispatched, left out):
  `bin\profile-picks-1217-verified3.txt`, now the play config.
- **Caution for offline sweeps:** with some pass masks the driver compiler runs away on ActivateRays
  (157 GB commit); run such compiles under a memory watchdog.
- **Where compute time goes now (1217g, city by day, whole session):** fd465200 0.62 ms/frame (47 VGPR),
  6d7fe774 0.20 (123), GI a53a7977 0.18 (170), then <= 0.17 each. Compute registers are no longer what
  limits day scenes; draws on the graphics queue are. ActivateRays matters at night/GI-heavy scenes
  (12/16 logs: up to 80 ms in one frame).

## 6c. Heavy-spot comparison

Save made at the heavy spot on 12/17 (backup `@WORK@\GTA6\save-backup-20261217-heavyspot`).
One exe (1217g), configs switched by env only, each run: load the save, no input, one Enter after the
pipeline compile, 150 s steady, then `pgo\ab_stats.py` (fps, graphics-queue time and gaps, GPU W/MHz/load,
CPU package W). Restore the save before every run so the time of day matches. Nothing else running (no
offline compiles: they take CPU package power from the game thread, which is at the 145 W cap).
Each config changes the shader cache key: first launch of each recompiles (~20 min).

| run | switches |
|---|---|
| A: before | none of the register work (no tails/exit/join/dead-old/profiles), fast math off |
| B: register work | tails + exit + join + dead-old + 71 profiles, fast math off |
| C: + fast math | B + `LARP_AMD_FAST_FP=1` |

**Results (12/17 16:14-16:25, `bin\ab_heavy.ps1`, all three from the warm cache, nothing else running):**

| run | fps median (min) | graphics queue ms/frame | of it gaps (sent, not begun) | GPU W / MHz / load | log |
|---|---|---|---|---|---|
| A: before | 28.0 (26.4) | 32.3 | 3.2 (2.5) | 130 / 2,228 / 97 % | `v4-manual-20261217-161410` |
| B: register work | 32.3 (30.6) | 27.0 | 3.9 (3.0) | 127 / 2,230 / 96 % | `v4-manual-20261217-161814` |
| C: + fast math (play config) | 34.7 (26.3) | 22.6 | 6.2 (4.0; 1.5 unsent) | 124 / 2,220 / 93 % | `v4-manual-20261217-162213` |

A -> B +15 % fps, -16 % GPU time per frame; A -> C **+24 % fps, -30 % GPU time per frame** (32.3 -> 22.6 ms).
In C the GPU idles 6.2 ms a frame between command lists (load 93 %): the frame is now set by the
submission side, not by shader time (section 7). C's minimum (26.3) is one dip in 150 s, while B's is 30.6.

First look at the spot with C while offline compiles ran (not a clean number): 26 fps; game thread
33 ms/frame inside `ExecuteCommandLists`, graphics queue 27.6 ms/frame of which 10 ms gaps, GPU 85 % /
105 W, CPU package 145 W. At this spot the CPU side (the layer's submission work) is now the limit.

## 7. What is left

- **GPU gaps between command lists**: ~110 submissions a frame, ~65 us each (AMD's guidance: 200-500 us of
  work per ExecuteCommandLists). 3.8 ms/frame "submission not yet sent", 2.9 "sent, not begun".
  Now the largest GPU-side cost; A/B of the existing submission switches under way.
- **ActivateRays** (256 VGPR, 192 B): the driver builds 15 compare chains of up to 258 states on
  readfirstlane'd values (11,186 `v_readfirstlane`), not present in our DXIL; SGPRs at 102/104.
- 334 ray-query compute shaders don't compile offline (need DXR-capable setup); ~8,600 mid-size pixel
  shaders unmeasured.

## Credits

vodka-rdna (VGLALALA) PRs 159, 164, 196; upstream larp ca64b8f7 (cool_fox 1e316adbe); optimization
profiles from nerofrizzy/Whiskey v0.1.1.
