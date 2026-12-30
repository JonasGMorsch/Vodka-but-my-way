# GPU-side work on revictory-next: ideas, what we tried, what is open
Living list, started 2026-12-05. Update after every finding. Evidence: `RUN_LOG.md` rows named below.
Code: `@WORK@\runners\revictory-next` (branch `next-main`, local only). Box: RX 6800 (RDNA2, 200 W), Xeon E5-2696 v3.
The ordered plan (steps 1-6: streaming copies, compute-queue time, async compute for the game's compute queue, copy engine for refreshes, barriers, older items) lives in `@WORK@\runners\updates\CPU-SPEEDUP-PLAN.md`, with a status section at the end.
Goal: the card sits at ~130 W of 200 W. Use the rest without breaking the picture or NVIDIA support.

## Status 2026-12-05: PARKED
The shader-register / per-dispatch work was judged too big for now and set aside. The unfinished code is parked as a WIP commit on `next-main` (`VICTORY_RT_STAMPS=all` per-dispatch timer, `VICTORY_HOST_WAVE64` switch); launcher `PLAY-REVICTORY-NEXT-1440-STAMPS.cmd` is ready but never run. Pick up from "Where the missing watts go" below.
Focus moved to: the FG async PR (branch `fsr-fg-async`, worktree `runners\revictory-fgpr`, text `runners\updates\PR-FSR-FG-ASYNC.md`) and upstream updates/PRs (#85 descriptor allocator = CPU side, which RGP says is the limit).

## Tools we have (how to measure)
- **RGP capture** (best ground truth): start `RadeonDeveloperPanelCLI.exe -m profiling -p victory -o <file> --rgp-capture-mode frame --rgp-sqtt-buffer-size high` BEFORE the game, type `c` to capture. Captures in `rgp\`.
  - `scripts\rgp_regs.py <a.rgp> [b.rgp]`: registers/scratch/wave per hardware stage, summary and compare.
  - `scripts\rgp_match.py`: match capture shaders to saved ones by hash. Does NOT work yet (hash mismatch).
- **Offline register check (no game):** `scripts\xl_variant.sh <tag> VAR=val ...` translates the 60 heaviest compute shaders (`rga\xl\h60.txt`) with `translate_dir`, compiles with rga for gfx1030, prints mean VGPRs/scratch vs the game's cache.
  - ALWAYS pass the launcher's GpuOpt env, or numbers are wrong: `VICTORY_PORT_CBV=1 VICTORY_SHADER_OPT=255 VICTORY_FAST_MATH=1 VICTORY_NATIVE_FP16=1 VICTORY_MESH_SPLIT=0 VICTORY_LEGACY_MUL=data`. With it the baseline matches the game exactly (173 VGPRs / 197 B scratch).
  - `translate_dir` example: `crates\victory-shader\examples\translate_dir.rs` (uncommitted), built in `target-tools`.
  - `scripts\rga_regs.py` (compute only; mesh is unsupported by rga, graphics needs a real input layout, `rga_pipes.py` does not work).
  - Run rga only with the game closed (36 threads hurt frame times).
- **Per-dispatch GPU time from the command line** (no RGP screenshots): `PLAY-REVICTORY-NEXT-1440-STAMPS.cmd` (`VICTORY_RT_STAMPS=all`, diag build), then `python scripts\stamps.py <log>`: costliest compute programs with ms/frame, us per dispatch, thread groups, console and PC registers.
- `scripts\rgp_queues.py <rgp> [frame]`: per-queue busy/idle/wait from an RGP capture. RGP itself has no command-line export.
- Saved shaders: launchers with `VICTORY_SHADER_SAVE` write `.cdxil`/`.dxil`/`.rs` + `pipelines.tsv` (`shaders-v2`, `shaders-fresh`).
- `scripts\console_regs.py`-style table: `rga\console-v2.tsv` = console stage, wave, VGPRs per shader.
- Always pre-warm (`play.ps1 -Warm`) before a timed run with a new cache, or faces/pipelines are missing.

## Done / banked
- **FG async compute** (commits `d40e1d4`, `f513e43`, `1e382b9`): HUD-less input COMPUTE_READ + double-buffered (fixed `0x887A0001`), menu shows every frame-generation switch. ~2.6% gain, the card's long gaps gone (RUN_LOG FGASYNC-AB-1440). Launcher `PLAY-REVICTORY-NEXT-*-FGASYNC.cmd`.
- VRAM 88 / room 95 overrides removed from launchers (upstream fixed it).
- Fresh vs cached shader translations: identical (RGP + byte compare). An earlier "fresh is heavier" claim was a tool-env mistake.

## Tried, dead (do not redo without a new reason)
- **64-lane waves on AMD** (`VICTORY_HOST_WAVE64=1`, uncommitted, off by default, AMD-only, NVIDIA untouched, in cache key) — RUN_LOG WAVE64-OFFLINE.
  - The 60 heaviest compute shaders are 32-lane on the console too: switch changes none.
  - Console compute: 837 at 32 lanes (mean 98 VGPRs), 565 at 64 lanes (mean 30, light).
  - Top 40 of the 64-lane ones: 15 change, VGPRs -29..+16, no spills either way. No win.
  - Keep or drop the code: undecided. Not worth an in-game run unless something new points at it.
- 36 rga threads while playing: hurts frame times.

## What RGP showed (1440p, RUN_LOG RGP-1440-FRESH-VS-CACHED)
- Heavy compute 1273, 1272, 571: 32-lane, 253–256 VGPRs, 4 waves per SIMD, two spill to scratch. ~3.7 ms/frame (~8%).
- Top mesh+pixel pipelines: 87–123 VGPRs, occupancy 8–11, ~18% of the frame (occupancy is fine there).
- Many pixel shaders run 64-lane at 250–256 VGPRs.
- Register growth: those heavy compute shaders use ~133 VGPRs on the console, ~173 on PC (6 hit 256 and spill).

## Queue picture (RUN_LOG RGP-QUEUES-1440, `scriptsgp_queues.py <rgp> [frame]`)
- All of the game's work goes through ONE graphics queue: ~660 command buffers per frame in ~38 ExecuteCommandLists calls.
- 56% of those command buffers run under 10 us, 72% under 100 us; the biggest 20 hold 36 of 96 ms of GPU time.
- Card waits ~13.5 ms at the frame start for the first submission (CPU side), then the queue is backed up (up to 285 waiting, median 30 ms submit->start).
- Compute queue: only FG async (~2.2 ms). Copy queues: under 1 ms. The game's compute queue is merged into the graphics queue.
- Caveat: inside the SQTT region the card is slowed by tracing, and the 30 ms idle at the end is the trace flush.

## Where the missing watts go (RUN_LOG RGP-PANES-1440)
- **GPU idle 38.6% of the frame, RGP verdict "CPU bound"**: the card waits for our submissions. Biggest single piece.
- **Busy but nearly empty**: long compute dispatches with only 1-20 thread groups (e.g. Dispatch(1,1,1) 336 us, Dispatch(16,1,1) 1.25 ms, a chain 7431-7445 ~6 ms). They use a few of the 60 CUs while they run.
- NOT the problem: barriers (1.2%), context rolls (low).
- Levers: run those small dispatches beside other work (async compute queue / no barrier between independent ones); find out what they are (shader hash per event) and why one group takes 0.3 ms (heavy-register shaders? serial loops?).

## Open ideas (ranked)
0. **Fewer, bigger command lists / fewer boundaries on the graphics queue**: confirm in RGP (Barriers pane, event timing) whether each command-list boundary drains the card; if so, merging the tiny ones is the cheapest way to fill the card.
0b. **Use the other queues**: game compute queue on the compute queue (plan step 3), refresh copies on the copy queue (plan step 4).
1. **Find why the card waits** (130 W): measure in RGP how much of the frame the card is idle (gaps between submissions) vs busy-but-slow. Older work (ANGLES.md, HANDOFF-60FPS.md) found the frame = the CPU submit lane with the card idle behind it. If that still holds, shader work cannot reach 200 W; CPU-side feeding is the lever.
2. **Register growth in the heavy shaders** (console 133 -> host 173, spills at 256): find which translation patterns inflate registers (per-shader diff of the 6 spilling ones; try `VICTORY_SHADER_OPT` bits one at a time with `xl_variant.sh`). Prize: part of ~3.7 ms/frame.
3. **Pixel shaders at 250–256 VGPRs, 64-lane**: graphics can't be measured offline with rga (mesh unsupported); use RGP captures for A/B instead.
4. Upstream PR #52 (RDNA2 compare-list split): relevant to the RX 6800, try it.
5. Keep-awake (`VICTORY_CARD_AWAKE=1`) launch-time A/B on this build.

## From the ordered plan, not done yet
- **Step 3 proper: the game's compute queue on a real D3D12 compute queue** (3.5-4 ms/frame of compute at 4K that could overlap drawing; up to ~8%). Only FG went async so far.
- **Step 4: copy engine takes the refresh copies** (bus saver, no CPU time). First check: `OpenExistingHeapFromAddress` on the title's memory.
- **Step 5: barriers/cache flushes**, analyse in the RGP captures we have.
- The 3-4 ms/frame the card idles between our ~15 submissions (fewer/earlier submissions).

## Other open items
- FG async PR: clean branch from upstream main with the 3 commits, default off; longer glitch check + a 4K check first; push only with approval.
- Commit `translate_dir.rs`.
- Older: PR #42 comment draft, purple ground glitch, prep-thread CPU gap, hitch every ~15–58 s (~2 s sweep correlation).

## Upstream PRs #57+ for performance (reviewed 2026-12-05)
- #85 descriptor slot bitmap (open): CPU-side allocator 2-15x faster in its benchmarks; we are CPU-bound (RGP: card idle ~39%). Best fps candidate. Untested in-game.
- #76 AMD Anti-Lag 2 (open, held by maintainer): latency, not fps. Maintainer's blockers: launcher overlap, SAFETY comments, wrong frame-type markers with FSR FG (FFX proxy swapchain already tags them), env read on a hot path, never run on AMD. amdxc64.dll exists on this box, so we could be its AMD test.
- #80 hardware RT (open): only with -RayTracing (we play without). RT then costs 4-5 ms instead of 10-14 on a 9070 XT; RX 6800 RT units weaker.
- #86 rehydration (open): -RayTracing only; +0.5-0.7 ms CPU.
- #52 (older): RDNA2 device-removed fix, relevant for stability.
- Merged #59 bench `-Report` JSON scorecard (avg/p95 fps, frame, prep): useful for our A/B tests. #71 LDS_BOUNDS on by default (small possible GPU cost; correctness fix, leave on). #65/#69/#70 off by default. #68/#77 budgets for small cards (not us). #74 RAM only.

## 4K busy street, v0.6.0 + #87 + #85 (RUN_LOG XPERF-UPD060-4K-BUSY, 2026-12-05)
- ~16 real fps. The card is fed ~99% of the time (our count + DxgKrnl GpuWork), clock steady ~1.81 GHz, yet ~120 W: the frame is GPU work that runs inefficiently (low occupancy / small serial dispatches / heavy-register shaders), not a card waiting for the CPU. At this spot the parked shader/per-dispatch work IS the lever; thin split is not.
- The near-maxed thread in Task Manager is FFX's "AMD FSR Interpolation Thread" (93% of a core, polling a fence), plus the "Presenter Thread" (54%, pacing spin). Lever to try: FFX swap chain config key FRAMEPACINGTUNING (allowWaitForSingleObjectOnFence = true, allowHybridSpin) to make them wait instead of spin; frees ~1.5 cores (Xeon turbo bins, hyper-thread siblings). Unverified gain.
- Thin: 16 workers ~33% each; the serial part is single long lists (28 ms, 4151 calls). Splitting more does not raise fps while the card is the limit.
