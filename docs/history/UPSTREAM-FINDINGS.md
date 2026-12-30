# Findings worth upstream PRs (larpcity/larp)

Problems that cost real GPU time, found on the V4 private build (0.7.6 + XeFG, RX 6800 / gfx1030). Each: what, evidence, fix state.

## 1. Dead-old missed the v_fmac/v_mac accumulator (correctness)
- `emit/dead_old.rs` used `ir::operand_reads`, which lists VALU sources only; the accumulator of fmac/mac/dot*c is read too. 24 wrong drops in GI a53a7977 → bright red wrong shading in world.
- Fix: `operand_regs()` adds the written VGPR for accumulating ops. Verified in world: shadow test SAME 142 / DIFFERENT 0 (address rule on), SAME 202 / 0 (address rule off).

## 2. Guard selects keep old values alive → GI spills (performance)
- Guarded VGPR writes become `select(guard, new, old)`; the old value stays live. GI a53a7977: 256 VGPR + 96 B spill.
- Fixed dead-old with the address rule off (`LARP_DEAD_OLD_ADDR=0`): 779 drops, 229 VGPR, 0 spill, output identical in world. GI in-world timing A/B still pending.

## 3. Huge compute shaders spill at 256 VGPR, console uses ~49 (performance, open)
- 39f0e9ae ScreenProbes_ActivateRays (~1.4 ms/frame on RX 6800): 256 VGPR + 5.6 KB spill, ~25k scratch instructions, 54k v_mov. Console: 49 VGPR.
- Also 6697dff1 GatherRaymarchedLocalLightsClassified16 (2.3 KB spill), 915ed81e scattering Gather_Classified (640 B).
- NOT the optimizer: every opt profile (balanced, aggressive, *remat, nohoist, nofixedremat) and every single pass off (LARP_SHADER_OPT bits) still gives 256 + spill. NOT guard selects alone either (NOGUARD: still 256 + spill).
- Our DXIL keeps ~113 values live across 2700 of 2800 blocks (values made at entry, used after the main loop). Investigation continues: console code structure vs ours.

## Tooling notes
- RGA dx12 (`rga -s dx12 -c gfx1030 --cs-blob X.dxil --rs-bin rs.bin --livereg`) gives VGPR/spill/live registers offline, no game needed.
- Unoptimized (LARP_SHADER_OPT=0) translations of big shaders make AMD's compiler use ~10 GB RAM each: don't run several at once on a 64 GB machine.
- A dx12_backend compile costs ~12 s fixed (device setup) even for small shaders; parallel backends scale fine (12 at once in 8 s).

## 4. Dropped v_readfirstlane hides wave-uniform values from the driver (performance, lead)
- Console ActivateRays (39f0e9ae) is mostly scalar code: 74.6k instructions, with s_or/s_add/s_mul/s_load_dwordx4 dominant and 1,989 v_readfirstlane. Our DXIL had only 4 waveReadLaneFirst.
- lower.rs takes the lane's own value when every lane holds the same (correct semantics), and opt.rs `fold_uniform_wave_reads` deletes the read when larp proves it uniform. AMD's compiler can't prove the same, so downstream scalar logic lands in VGPRs.
- Experiment `LARP_EXP_RFL_HINT=1` (keep the read in the alike branch): 39f spill 5,616 → 3,728 B, ISA 1.02 MB → 532 KB. Only 435 of ~1,990 reads hit that branch; the rest take the general path and the optimizer folds them. `LARP_EXP_RFL_KEEP=1` (no fold) measurement was pending. Not yet verified in world.
- Tooling: RGA's dx12 mode lets one copy work at a time; call `utils/dx12/dx12_backend.exe --comp-dxbc X --rs-bin rs.bin -b out.bin` directly (parallel-safe; note: `-c <id>` is ignored for DX12, it always compiles for the installed GPU) and read `.vgpr_count` / `.scratch_memory_size` with `llvm-readobj --notes out.bin`.
- KEEP+HINT results (both on; KEEP alone barely moves: 39f 5,616, 6697 2,336, a53 96 B; 462 reads kept): 39f 5,616 → 3,728 B; 6697 2,288 → 2,400 B; 915e 640 B (same); GI a53a7977 96 → 0 B with no dead-old needed. ISA then has 20,487 v_readfirstlane, SGPRs at 102-104 of 106 and 3,521 v_readlane (scalar registers spilled into vector lanes). Next limit: scalar register pressure.

## 5. Re-emitting loads in DXIL doesn't help: AMD's compiler merges them back (12/16)
- Console 39f has 1,889 buffer_load_format_x (it reloads data near each use); ours 369. Our DXIL has 426 buffer loads with all larp passes on, 937 with FIXED (bit 64) off, 1,209 with FIXED+FOLD off, 4,355 with all off. Several passes each remove the same reloads, so one bit off alone changes nothing (except FIXED).
- But the compiled code has exactly 369 buffer loads for 426, 506 and 937 DXIL loads: the driver's own redundancy removal merges reloads of read-only buffers. Spill barely moves (3,728 → 3,696 B; 3,072 B with DEAD off too).
- So shortening live ranges must happen in a form the driver can't merge, not by emitting duplicate loads.

## 6. Spill census, all 2,682 compute shaders, RX 6800 (12/16, without RFL experiments)
- 52 spill. 32 of them are GatherRaymarchedLocalLightsClassified variants (2.0-3.3 KB each, 70 KB total); then ActivateRays 5.6 KB, 8 scattering Gather_Classified (~600 B), 11 others (16 B-1.8 KB). 65 shaders sit at exactly 256 VGPR.
- 334 raytracing shaders don't compile offline with the shared root signature (need their own).
- Method: `census_fast.sh` (dx12_backend in parallel, 36 at once, ~25 min for all) + readobj notes.

## Tooling notes (2)
- Unoptimized (LARP_SHADER_OPT=0) or FIXED+FOLD-off translations of the biggest shaders make AMD's compiler grow to 25-65 GB: on a 64 GB machine run one at a time under a memory watchdog (`pgo/memcap.ps1`, kills a compile past 40 GB).

## 7. First-lane hints help a few huge shaders and hurt many others a little (12/16)
- KEEP+HINT on the 65 shaders at 256 VGPR (RX 6800, offline): better on 3 (ActivateRays 5,616 → 3,728 B, light raymarch 9c15f00b 2,880 → 2,128 B, GI a53a7977 96 → 0 B), worse on 37 (+16 to +128 B, one 0 → 400 B); total about even (85.0 → 86.3 KB).
- So a blanket switch is wrong; `LARP_EXP_RFL_HINT` / `_KEEP` now take a hash list. Upstream would want a heuristic (e.g. shaders with long uniform loops), not a list.
- Marking scalar-register joins as uniform too (`LARP_EXP_SPHI_RFL`) is worse (39f 4,256 B).
- Pitfall: an experiment switch read with an on-by-default helper is on when unset. Experiment switches must be off unless set.

## 8. Light raymarch family (GatherRaymarchedLocalLightsClassified, 32 shaders): not the legacy multiply (12/17)
- Console 6697dff1: 1,268 v_mul_legacy_f32, 110 v_cndmask; ours 1,626 v_cndmask (AMD default turns FAST_MUL_LEGACY/FAST_FP/CLASS_CONE_MUL off, so each legacy multiply is two compares + or + select).
- But turning them on doesn't fix the spill: bits 256+16384 → total over 65 shaders 85.0 → 84.3 KB; LARP_AMD_FAST_FP=1 (selects 1,432 → 420 in 6697) → 84.5 KB; 6697 stays 2,288 B either way.
- At its peak 168 of ~187 live values are per-lane; ~20 are light data loaded at the top of the main light loop (normal, console has it too).

## 9. The fix exists: VGLALALA/vodka-rdna PRs 159 + 196 (12/17)
- Ported both into larp-134v4 as off-by-default switches (`LARP_LOOP_TAILS`, `LARP_LOOP_EXIT`, hash lists allowed). Root cause per those PRs: AMD's StructurizeCFG (a) turns tail-merged joins inside loops into path-id state machines with extra loop-carried VGPRs, and (b) wraps bodies in divergent EXEC masks when every loop-limit latch exits through a shared `ret void` block.
- RX 6800 offline, the 65 shaders at 256 VGPR: base 85.0 KB spill in 45 shaders → tails 61.7 KB → exit 2.8 KB (2 shaders) → tails+exit 256 B (2 shaders), 63 of 65 under 256 VGPR. 6697 light raymarch 256+2,288 B → 145 VGPR, 0 B. ActivateRays 5,616 → 208 B.
- Our HINT/KEEP adds nothing on top (592 B). Their part 1 of PR 159 is the same idea as HINT.
- LOOP_EXIT semantics change: a loop that hits LOOP_LIMIT now leaves the loop instead of ending the invocation. Needs in-world validation.
- RGA can compile for other GPUs with `--offline` (uses its bundled amdxc64 through withDll + umdrepoint.dll); plain dx12_backend `-c` is ignored.
- Full census, all 2,682 compute shaders (RX 6800, tails+exit): spilling 52 → 9, total spill 87.7 KB → 2.4 KB, shaders at 256 VGPR 65 → 2. The 7 small ones left at 64-128 VGPR are unchanged from base (local arrays, not register pressure). Register spill left: ActivateRays 208 B, GI a53a7977 48 B. All 25,694 shaders translate with no errors.
- JOIN_EDGES (`skip_empty_edges`, upstream larp ca64b8f7, also vodka-rdna PR 164; not in 0.7.6) ported as `LARP_JOIN_EDGES`: alone 85.0 → 25.9 KB; with tails+exit 256 → 192 B (only ActivateRays left, 192 B). GI 0 B with it, no dead-old needed.
- With tails+exit, HINT makes ActivateRays worse (208 → 688 B): drop the HINT/KEEP list when the loop passes are on. GI + dead-old: 170 VGPR, 0 B.
- In-world shadow test (diag exe 1217d, `LARP_SHADOW_MODE=loops`, 12/17 01:35-02:01): GI a53a7977 369/369 SAME. Scattering 915ed81e 998 SAME / 62 DIFFERENT (22 of 106 tests, 12-524 B of 28-440 KB, outputs t1+11..13 only): self-check run pending to tell nondeterminism from float differences. ActivateRays writes only buffers (not comparable by this test); 6697/9c15 never ran at the test spot.
- Self-check (same translation twice) on 915ed81e: 482 SAME / 98 DIFFERENT, same outputs and sizes: the scattering gather is not deterministic by itself, so its loops-mode differences (62/1,060) are its own noise. Tails+exit pass the shadow test.

## 12/17 night: past the spill
- ActivateRays (39f0) machine code with tails+exit+join: 11,186 `v_readfirstlane`, 15 compare chains of ~68-160 cases on a readfirstlane'd value (`s_cmp_eq sN, K` / `s_cbranch_scc1`), built by the AMD compiler itself: the DXIL has no switch, no constant-chain compares, is reducible, and its loops have 1-2 exits. Its main ray loop covers 1,242 of 2,085 blocks with 113 values live at its header, 110 of them wave-uniform in the DXIL. The loop-tails growth cap is not the limit (no rollback; +25%, +50%, +100%, unlimited all give the same).
- Upstream's per-shader optimization profiles (`LARP_SHADER_PROFILES`, from Whiskey) on top of tails+exit+join, 65 heaviest compute shaders: VGPR sum default 9,821, aggressive 9,557, aggressivesinkremat 8,919, loopOnlyDesc 12,041 (but ActivateRays spill 192 -> 80 B). Best per shader: 45 shaders gain waves (sum of waves/SIMD 427 -> 482); 32 light raymarch variants 145 -> 128 VGPR (6 -> 8 waves).
- Pixel shaders (offline, generated pass-through vertex shader, wide root signature `rsg.bin`): 958 smallest-first sample: no spill, max 256 VGPR (eye glints PS), 25 at 128+. The 2,500 largest: in progress.
- Offline (`--offline`) AMD compiler in RGA has no gfx1030 target: RX 6800 numbers need the installed driver (~40-110 pixel pipelines per minute).
- Pixel shaders, tails+exit, RX 6800 driver: the 2,467 largest (of 2,500 tried) + 958 smallest: 0 spill. 66 at 200+ VGPR, 5 at 256 (TL_PS_*_PBR_MATERIAL_EYE_* glints/retroreflection variants, i.e. character shaders). The remaining ~8,600 mid-size ones were not compiled.
- JOIN_EDGES in world (diag 1217e): GI 1575/1575 SAME; light raymarch 6697: outputs t1+8/11/13 18/18 SAME, t1+9/10/12 differ but they also differ 454/454 in a self-check (the same translation twice), so they accumulate and can't be compared this way.
- Profile picks in world (diag 1217f, `LARP_SHADOW_PROFILES`, candidate = tails+exit+join+profiles vs title tails+exit): 46 watched, 24,078 SAME / 421 DIFFERENT, all the differences in 5 shaders (scattering-like outputs t1+11..13). Those 5, be14 (1 comparison) and ActivateRays (buffers only) are left out: `bin\profile-picks-1217-verified.txt`, 38 shaders.
- Full compute census, everything on (tails+exit+join+dead-old): spill 1,392 B in 8 shaders (was 87,712 in 52), 1 at 256 VGPR (ActivateRays). 334 compute shaders don't compile offline (ray queries).
- Profile census on the 933 compute shaders at 104+ VGPR: 77 more gain waves (+79). In world 31 of them ran: 7,599 SAME / 0 DIFFERENT; the other 46 never ran at the test spot and stay out. Play list `bin\profile-picks-1217-verified.txt`: 69 shaders.
- Play build 1217g (12/17 06:00): loop tails + loop exit + JOIN_EDGES + 69 verified profile picks + dead-old on GI; HINT/KEEP off.
