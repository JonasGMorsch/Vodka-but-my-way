# PR catalog — skuza-oss/vodka open PRs (scan 2026-12-20 ~01:20)

Source: GitHub API `repos/skuza-oss/vodka/pulls?state=open&sort=updated&direction=desc` pages 1–2 =
200 newest open PRs (raw `@HOME@\AppData\Local\Temp\opencode\prdiffs\open_prs_20261220.json`;
shortlisted diffs/meta `prdiffs\<n>_20261220.diff` / `meta_<n>_20261220.json`).
Apply checks are read-only `git apply --check` against our branch `private/vodka077-v081` @ `c688a0b`
(v0.8.1 + our fixes below). No push, comment or PR post without the owner's explicit OK.

## Already in V5 / tested

- **In our stack:** our #4113 (RDNA 2 register pressure / GI, `LARP_CSE_LOCAL=bools` default, loop
  tails/exit/join, dead-old, profiles/fast math), our #4114 (XeFG own compute queue + async ordering
  fix), #3607 + RDNA 2 FSR 3.1.6 default (ported from VGLALALA/vodka-rdna #328), #4089 (`Held::Run`
  coalescing), #1738 (sink URem/fsub FMA), #1141 (`arcp`), #4539 (descriptor copy/placed-SRV/RT scratch
  CPU fast paths), stripped DoF composite + FSR card-zone marker, barrier `global_takes` clamp,
  `LARP_AUTO_ENTER` test hooks.
- **Tested / rejected:** #4538 heapfeed fast paths (neutral at 1440p, worse at 4K, no prep gain);
  RT enhanced-barrier (#394 adaptation); 5-PR shader bundle (#2511/#2991/#2085 added to #1738/#1141);
  `LARP_SUBMIT_AHEAD=1` static night spot neutral (live fast-driving test done/under review, on in
  `manual.ps1` temporarily).

## New / relevant open PRs (apply-checked on c688a0b)

### CPU / host / copy / streaming / long-session memory

| PR | title / why | size | apply | priority / notes |
|---|---|---|---|---|
| #4566 | GPU: avoid repeated linear membership scans in long card-copy plans (`host.rs`, `host/copy_keys.rs`) | +112/-10, 2f | clean | **TESTED 12/20 — REJECTED.** Built C1F309E4 (0 WHEA/warnings), 3 unit tests pass (test-only HashMap import fix committed 8b886be). vs fresh B81AC49B control at 03:11/03:14: 1440p 41.1 vs 40.7 fps (+0.4 noise; one 148 ms hitch vs control max 30 ms), 4K 30.9 vs 31.0 fps (−0.1; p50 32.5 vs 32.2 ms, prep 5.4 vs 5.3 ms). Neutral/negative, no prep gain at 4K → rejected, branch deleted, exe archived @WORK@/old\larp-134-v081cpu4566-C1F309E4.exe. Note machine drifted ~7–9% slower than 21:36 baseline (fresh control 40.7/31.0 vs old 43.5/33.9); always use paired fresh controls. |
| **#4043** | perf(hle): port larp-frontier `LARP_FILES_BUFFERED`, `LARP_DSTORAGE_STAGING_MB`, `LARP_COPY_MEMO` (`descriptor/host.rs`, `draw.rs`, `list.rs`, `manifest.rs`, HLE dstorage/files); all defaults off, added to manifest RUNTIME_ONLY; COPY_MEMO skips repeated linear membership scans in card-copy plans | +112? | clean | **Static 12/20:** `LARP_COPY_MEMO=1` (activation logged) **neutral/negative** — 1440p 39.7 vs 40.3/40.7 control, 4K 30.8 vs 30.9/31.0, prep flat → keep off. Dynamic `LARP_FILES_BUFFERED=1` / `LARP_DSTORAGE_STAGING_MB=256` (staging floor 96 MiB) still untested (needs driving pass). |
| **#4611** | perf(gpu): share alias-pool host copies on cards up to 16 GB: `ALIAS_SHARE_UNDER` 17 GiB makes `cardmem::share_pool()` auto-on for 10–17 GiB (our RX 6800 16 GB), saves VRAM/RAM; tight-budget heuristics still use 10 GiB | +37/-14, 1f | clean | **In memfix build 1B6CDCE2:** active on our card (`AliasPool` 1755/2514 MB in 1 heap) but **VRAM used +352/448 MB higher** (not the PR's claimed savings), static fps neutral (40.0/31.2). Same-exe A/B `LARP_ALIAS_SHARE=0` vs default: 1440p **40.6 vs 40.0 fps (−0.6, frame 24.6→25.1 ms p50, gfx 19.7→20.3)**, 4K 31.1 vs 31.1 identical → **REJECTED/off** (memfix stack dropped). |
| **#4617** | fix(pipeline): cap warm-start pipeline preload by card memory (`pipeline/make.rs`; AMD kept host pipeline code lives in card memory; drawn list grows across long sessions → copies to system RAM / pressure) | +141/-26, 1f | clean | **In memfix build:** `preload_card_stopped=false` on our 16 GB card at this save (kept_preloaded=20933 unchanged); inert here, robustness for 8–12 GB cards; memfix stack rejected (no benefit on our card). |
| **#4614** | perf(gpu): residency priority tiers so WDDM evicts streamed textures and upload memory first (`residency_priority.rs` + 9 files; low/high tiers via `SetResidencyPriority` for committed RT/depth etc.; placed inherit heap) | +403/-2, 10f | **clean** | **ACCEPTED 12/20, installed 3E38940D.** Same-exe A/B `LARP_RESIDENCY_PRIORITY=0` vs default: 1440p **43.2 → 44.0 fps**, p50 23.1→22.7 ms, p99 25.4→24.9, worst5s 27.4→25.1; 4K 34.0/34.0 identical, CPU power 131.2→129.3 W. Candidate vs fresh control mixed noise (43.3/34.0 vs 44.0/33.7). Non-regressing/positive, default on. |
| **#4608** | fix(gpu): bound VRAM paging waits and shed memory on full cards (heartbeat on `residency::wait_for_untimed`, texevents drain stall notes, shed; mostly 8–10 GB cards) | +263/-19, 7f | **clean** | **ACCEPTED 12/20, installed 3E38940D (stacked with #4614, aeedde9).** Manifest RUNTIME_ONLY conflict with #4614 resolved manually (LARP_PAGING_SHED). No paging stalls on static (inactive); stall-visibility/memory-shed hardening default on. |
| **#4615** | fix(gpu): keep the title's budget for streaming categories ≤64 MiB, floor auto target (`pager.rs`) | +40/-8, 1f | clean | **In memfix build:** inert on ≥10 GiB cards (our RX 6800 unaffected); small-card robustness fix; memfix stack dropped (inert on our card). |
| **#4618** | perf(gpu): opt-in adaptive Upload pool refill (`heaps/upload.rs`, 5 env switches, defaults off) | +744/-24, 3f | clean | Catalog; opt-in streaming/upload test later. |
| **#4619** | perf(gpu,launcher): opt-in tiered kept-mip trimming, view-based residency, RX 9000 launcher default | +512/-15, 18f | clean | Catalog; opt-in. |
| **#4620** | perf(gpu): opt-in recording of independent mip uploads ahead of submission (`host/mip_early.rs` + helper thread) | +535/-42, 4f | clean | Catalog; streaming-stutter candidate if upload bursts show up. |
| #3792 | late-session card-memory stutter on 12 GB cards (`SHARE_UNDER`, pressure steps) | +23/-14, 1f | **conflict** (cardmem.rs:345) | Not applicable cleanly; 12 GB-focused. |
| #4604 | perf(shader): duplicate side-entered loop tails on AMD (`tail.rs` + vendor default all native AMD) | 8f/1270 | **not needed** | **Checked 12/20: functionally identical to our #4113 `emit/bitcode/tails.rs`** (upstream file swapped in: shader tests 320 passed; `git diff -w` only comments/formatting; default differs only for non-RDNA2 AMD). Pass already active on our RDNA2 via `LARP_LOOP_TAILS`; no build/perf delta possible. |

### GPU work / barriers / shader / 4K frame generation

| PR | title / why | size | apply | priority / notes |
|---|---|---|---|---|
| **#4621** | perf(gpu): opt-in DCC/HTILE preservation on shader-resource layouts (`LARP_KEEP_SRV_LAYOUT=1`, default off; avoids widening SHADER_SOURCE to GENERIC_READ+copies forcing DCC/HTILE decompress on RDNA; adds fast read-copy layout resolve) | +419/-17, 5f | **clean** | **Static 12/20: neutral/negative** — 1440p 40.3 equal; 4K single 31.1 looked tiny-better but back-to-back recheck 30.6 vs 30.9 unset, gaps 4.06 vs 3.65 → **keep off**. |
| **#4626** | fix(gpu): split 2D light-atlas sprite `ExecuteIndirect` (`2561af9577c47289`, `ptfx_CS_lightAtlas_Sprite`; >65,535 groups bug/crash; adds `shaders/replace/2561af9577c47289.compute.hlsl` + views) | +222/-22, 6f | **clean** | **TESTED 12/20 in 77EBAF75 stack — REJECTED.** Regression 1440p 42.0 vs 44.0 fps (−2.0, p50 +1.1 ms), 4K 33.3 vs 34.2 (−0.9, p50 +0.8 ms); cardzones pin it on `compute 2561af9577c47289` now 1.22–1.34 ms @1440p / ~1.1 ms @4K vs absent top-40 in control (<0.4 ms): 2D split/group-base makes previously dropped/clamped light-atlas groups actually run (correctness/crash fix #2652) and costs ~1 ms/frame. Keep out unless 2561af resets appear; exe/shader-replace archived. |
| **#4605** | fix(shader): keep RDNA 2 indirect-lighting program `0x3e7c51f5a390d0f0` descriptor indices per lane by default (plus decals `0x3e28ebd6128bd351`; nonuniform heap handle cleanup) | +128/-24, 5f | **clean** | **ACCEPTED 12/20, installed A3FE6C92 (f01b9dd).** Tested with #4613 only (without #4626): 1440p 43.5 vs 43.8 control, 4K 33.7 vs 33.7; p50/p99 equal; shader tests 320 passed. |
| **#4613** | shader(by_hash): promote 6 Wave32 fallback compute shaders (`64x1x1`/`8x8x1`) to `Rule::LanePairs` | +11/-0, 1f | **clean** | **ACCEPTED 12/20, installed A3FE6C92 (f01b9dd), stacked with #4605.** 4K compute 5.8 vs 6.0 ms, better worst tails 31.3/36 vs 33.5/46 ms; 1440p neutral. |
| **#4629** | fix(shader): ask `isHelperLane` once at entry for RDNA discard programs (#1832; draft, RX 7600/7800 hang) | +72/-2, 3f | **clean** | RDNA 3 hang draft; lower relevance RX 6800. |
| #4603 | perf(shader): NaN/Inf-safe fast math on RX 6000/7000 (narrower than our fast-math default) | - | - | Catalog only; our #4113 already defaults fast math. |
| #4587 | raise anisotropic samplers to 16x on AMD hosts | - | - | Quality/bandwidth; catalog only. |
| #4585 | ease upscaler's negative texture LOD bias toward 0 | - | - | Image quality; catalog only. |
| #4583 | opt-in separate interface plane at 4K for frame generation (`LARP_4K_UI_PLANE=1`; keeps title UI plane on at 4K so HUD/minimap aren't interpolated; uses existing UI-target budget path) | +84/-8, 4f | clean | 4K FG UI correctness, not CPU perf; relevant to 4K XeFG output study. |
| #4574 | XeFG 3x/4x on AMD/NVIDIA | +1408/-54, 27f | conflict | Not needed: 2x at 30 real fps already fills 60 Hz; catalog. |
| #4592 | opt-in GPU-clock pacing for manual FSR 2x on own presentation queue | +488/-36, 6f | conflict | Manual FSR path, not XeFG; catalog. |
| #4586/#4577/#4578/#4579/#4581 | FSR FG proxy / Anti-Lag 2 / pause FSR FG at high camera speed / HUD-less input / debug view | - | - | FSR not XeFG; catalog only. |

### Cataloged, not relevant to our steady path

- Input/UI/launcher/docs/CI/tests: #4631, #3946, #4600, #3589, #2126, #4420, #4564, #4138, #4509, #4548,
  #3493, #4372, #4409, #3714, #4408, #347? etc.; #4582 restart-only F10, #4580 motion blur multiplier,
  #4594 retail settings, #4607 RDNA hang shaders out of kills-go-on (correctness), #3657/#2746 DLSS-G,
  #4596 XeSS reactive mask/quality, #4202 DLSS RR hold, #4042 HDR, #4057 RT local-shadow fix, #4206/#4207
  benchmarks, NV-only #3517/#4251, neural rendering #4601/#4606/#4616/#2531/#4593, etc.
- #4538 (heapfeed fast paths) updated on GitHub; already tested from the 12/19 diff and rejected.

## 2026-12-20 07:00 fresh upstream scan (PRs #4653-#4696)

| PR | title / why | size | apply | priority / notes |
|---|---|---|---|---|
| **#4693** | perf(subrender): split RT BVH `phase=78` (0x0093CD10→0x016EF290, longest remaining serial bar ~7.9 ms) across 2 subrender workers; stages 1/2 in A, 3B skinning+BLAS/TLAS in B; fail-closed byte checks, epoch guard; default on, kill `LARP_P78_SPLIT=0` | +1360/-48, 2f | **clean** | **TESTED 12/20 in 7B58F73E — REJECTED.** At workers=6 (splits active, log `phase=78 split: installed`): 1440p ON 44.5 vs OFF 45.0 (−0.5 fps, p99 25.6 vs 23.8 worse); 4K ON 34.0 vs OFF 33.7 (+0.3, p99 −0.3) — mixed/no clear gain, 1360-line unsafe hook not justified. Side finding: splits only install when `LARP_SUBRENDER_WORKERS>5`; accepted A3FE6C92 at workers=6 itself wins 1440p 44.3 vs 43.2 (prep 5.45 vs 7.45, gaps 1.65 vs 4.52) → adopted workers=6, no #4693 code. |
| **#4696** | perf(gpu): skip global PRIVATE lock when empty (`PRIVATE_COUNT` atomic) and remove by key range on COM release in `object.rs` | +128/-3, 1f | **clean** | **ACCEPTED 12/20, installed BA593DC3 (898408f).** Static 1440p 44.4 vs44.7 control (p50 22.4 both, p99 24.2 vs24.6, CPU −3W), 4K 33.7 vs33.6 (p50 29.6 vs29.8); non-regressing default, no cache/shader impact. |
| **#4683** | perf(gpu): AVX2 shadow-memory changed-range scan (32 bytes at a time; scalar fallback) in `shadow.rs` | +98, 1f | **clean** | **ACCEPTED 12/20, installed BA593DC3 (898408f), stacked with #4696.** Non-regressing static (0 errors); AVX2 path on our Xeon. |
| **#4678** | fix(gpu): refund `Queue::bytes` for cancelled/panicked texture reads and skip detiling on cancelled reads (`texevents.rs`) | +501/-51, 1f | **clean** | **ACCEPTED 12/20, installed 21186B1C (81cbf7b), stacked with #4657/#4691.** Static 1440p 44.3 vs44.3, 4K 34.3 vs34.0 control (p50 29.1 vs29.4, worst 30.3 vs32.8); no cache impact. |
| **#4657** | fix(hle): retry DirectStorage reads on all 7 transient resource errors (`dstorage.rs`) | +120/-19, 1f | **clean** | **ACCEPTED 12/20, installed 21186B1C (81cbf7b).** Robustness under memory pressure; static neutral (no errors). |
| **#4691** | fix(gpu): don't record failed VirtualAlloc commits in wcdemand LIVE map (+ counter) | +159/-32, 1f | **clean** | **ACCEPTED 12/20, installed 21186B1C (81cbf7b).** Commit-pressure correctness fix; static neutral. |
| #4695 | fix(shader): classify DXIL derivatives (opcodes 83..=86) as lane-dependent in opt passes | +189/-17, 2f | **clean** | Correctness in CSE/hoist/sink; changes translator → pipeline rebuild; not perf. |
| **#4694** | perf(shader): skip dead allocations in `fuse_same_cond_diamonds`, cache phi regions in `wave_uniformity_impl` (identical output) | +271/-106, 2f | **clean** | Translator compile speed only (startup/first-build); not runtime fps. |
| #4661 | fix(pipeline): shadow draws wait for lasting pipeline instead of skipped (missing cascades during compile) | +87/-2, 5f | **clean** | Warm-cache mostly irrelevant; pop-in fix. |
| #4659 | fix(rt): hold RT dispatches for first 60 frames after world load on AMD (`LARP_RT_HOLD_FRAMES`) | +109/-2, 3f | **clean** | AMD world-load RT hang fix; not observed on RX 6800; delays RT. |
| #4660 | opt-in GPU mesh indirect argument clamp (`LARP_GUARD_MESH_INDIRECT=1`) | +78, 3f | **clean** | Opt-in diagnostic/guard for RX 7900 XT hangs. |
| #4653 | opt-in join wake of job workers when main thread joins task graph (`LARP_JOIN_WAKE=1`) | +242, 4f | **clean** | Opt-in CPU latency; test with driving pass if wanted. |
| #4656 | opt-in highest translator boost + DirectStorage yield (`LARP_THIN_BOOST=highest`, `LARP_DSTORAGE_YIELD_MS`) | +136/-9, 4f | **clean** | Opt-in compile-time scheduling. |
| #4680/#4681 | LARP_HEAP_DIRECT 4 KiB stripes/64 shards + tighten post_cut fallback window | +150/+12, 2f/1f | **clean** | Targets opt-in `LARP_HEAP_DIRECT` (not enabled on our play path). |
| #4664 | opt-in sparse residency check diagnostic (`LARP_SPARSE_CHECK=1`) | +239/-3, 4f | **clean** | Diagnostics only. |
| #4663/#4662/#4665/#4666/#4671/#4672/#4673/#4682/#4684/#4686/#4687/#4689 | cache packfiles, prepare replay, input, mods, ultrawide, Bink skip, DLSS-NR, visual masks, BOM, guards | - | - | Catalog only (not runtime perf for our path). |

## Next testing order (only after the owner stops playing; no builds/tests during play)

1. **Installed 21186B1C** (81cbf7b) with #4678/#4657/#4691 accepted; workers=6 confirmed twice incl 8-run
   symmetric A/B at 09:55-10:21: **w8 1440p 40.1 vs w6 41.15 fps (−1.0), 4K identical**; keep 6.
   Remaining queue: #4695 derivative opt classification (shader correctness), #4661/#4659/#4660/#4653/
   #4656/#4680/#4681/#4664/#4694 cataloged; dynamic flag drive tests need user driving; BIOS HT-off last.
2. **Dynamic flag drive tests** on flags exe `6C2AD33A` (needs fast-driving gameplay pass): DStorage group
   `LARP_FILES_BUFFERED=1;LARP_DSTORAGE_STAGING_MB=256`, upload/mip group `LARP_MIP_EARLY=1;
   LARP_UPLOAD_ADAPTIVE=1`, residency group `LARP_SMART_TRIM=1;LARP_VIEW_RESIDENCY=1`, and visual-only
   `LARP_4K_UI_PLANE=1`. `LARP_COPY_MEMO` / `LARP_KEEP_SRV_LAYOUT` static-screened neutral → keep off.
3. **Later:** #4604 already present via our #4113 (functionally identical); #4626 keep out unless 2561af
   resets appear; #4602 group-barrier loop fold, #4629 RDNA3, #4695 derivative opt classification if
   evaluating shader correctness; BIOS HT-off test last.
4. **BIOS HT-off test** last (user does BIOS; reboot resets drift), then fresh paired controls.
5. Re-scan pages 3+ / updated PRs periodically. **Never push/comment/post without explicit user OK.**
