# Fast-drive testing: how to test quickly, where the problems are, what not to repeat

For any agent working on `@WORK@\runners\vodka077v5` (branch `v7/stack`) and
`@WORK@\GTA6\PrivateBuildV6`. Written 2026-12-23. Append new findings at the end, with date and run ids.

## 1. Targets (user, 12/23)

- 30+ **real** fps at all times on fast-drive. Real = game frames, not generated pictures.
- No stutters.
- Generated picture on screen at exactly half the real frame time. Main screen: 2560x1440, 180 Hz.
- Order of work: V7, at 720p internal first (CPU side), then 960p internal. Output is 1440p in both.
- V5 and V6 used less CPU per frame: look there for ideas. The CPU package is capped at about 145 W, so work saved
  on *any* thread can come back as clock speed.

## 2. Where the problems are

Fast-drive is 172 s: noon at 0 s, night at 30 s, noon at 60 s, night from 90 s to the end. Measured with `where.py`
on four full 720p runs (2x V6 B43 PlaceValues-only, 2x V7 33CCF722). All four show the same places:

| Seconds | Real fps | Frames under 30 fps, per run | Note |
|---|---|---|---|
| 140-150 | 31.6-32.7 | 70-93 | worst window |
| 130-140, 150-160 | 34.2-35.3 | 40-60 | around it |
| 100-120 | 32.7-33.8 | 32-65 per 10 s | second worst |
| 70-80, 40-50 | 35.0-36.3 | 22-37 | |
| 10-30 | 42.2-46.4 | 0-8 | light, tells you little |

- 7-8% of all real frames are over 33.4 ms (under 30 fps). p99 is 41-43 ms and the longest is usually about 55 ms.
  So the main problem is **steady heavy frames in the dense streets**, not rare spikes.
- Rare long frames (140, 400, 478 ms) appear in single runs, some at the start. Do not judge a build by `max` of one run.
- V7 and V6 differ by less in these windows than the windows differ from each other.

## 3. Quick loop: test the bad part first

`fast-drive-short` is the last 45 s of fast-drive (from 126.7 s), at night. It covers the worst window, on the same
road at the same speed. A run takes about 1 min 40 s in total. File: `virage\virage-v0.7.3.post1-win-x64\tracks\zones\fast-drive-short.toml`.

Use it to accept or drop an idea quickly. Then confirm on the full `fast-drive`. The short track **cannot** show:
stutters from loading the city while driving in (it teleports there), the day/night switches, or the 100-120 s window.

```powershell
@WORK@\GTA6\PrivateBuildV6\bin\ab_interleave.ps1 -Order v7snap,v6place,v6place,v7snap -Track fast-drive-short -Tag mytest
```

- `-Order` alternates configs. They are defined at the top of the script (exe, shader pack, extra env); add yours there.
- `-Scale performance` = 720p internal (default now), `quality` = 960p. Leave `-Track` out for the full route.
- It records PresentMon (when pictures reach the screen) and power/load sensors, and stops if the installed exe
  does not come back as it was.
- Prefer env switches over new builds: a new exe costs the owner a long driver shader recompile.
- Nothing else may run during a run: no builds, no log parsing, no polling loops.

Then read the results (both in `bin`):

```powershell
py -3.11 -I @WORK@\GTA6\PrivateBuildV6\bin\pace.py mytest
```

```powershell
py -3.11 -I @WORK@\GTA6\PrivateBuildV6\bin\where.py -b 10 RUN_ID_1 RUN_ID_2
```

- `pace.py <tag>`: on-screen spacing, dropped pictures, real fps, share of time under 30 fps, CPU W, load, J per frame.
- `where.py <run ids>`: real fps and slow frames by position on the route. Run ids are in `logs\ab-interleave.txt`.

## 4. Traps that already cost time

1. **Picture p50/p95/p99 from `frames.csv` are not frame times.** With 2x generation, presents are *sent* in pairs:
   about 0.3-0.5 ms apart, then a long gap. The CSV's p50 (16-18 ms) means nothing and its p99 is only a rough guide.
   Use real frames (`where.py`) and screen times (`pace.py`).
2. **Sent is not shown.** Those pairs do not reach the screen together. XeSS FG holds the second picture back.
   Only PresentMon's display times can judge pacing.
3. **One run proves nothing under about 1 fps.** The same B43 exe gave 75.05 / p99 35.52 and 74.09 / p99 36.65 in the
   same hour. 35.52 is one lucky run, not a line to beat with one run. Alternate and repeat.
4. Say both numbers.
5. `bench-virage.ps1 -Ohm` never recorded sensors before 12/23: its own `$ohm` variable cleared the switch. Fixed.
   (Numbers from the separate `run_bench_ohm.ps1` wrapper are not affected.)
6. PresentMon needs a different session name for each run, or ending one run closes the next recording. Fixed in `ab_interleave.ps1`.
7. The second present of a pair is sometimes sent 2-10 ms late, so "under 5 ms = second of a pair" misses it and
   hides exactly the badly spaced pictures. `pace.py` and `where.py` look for the local minimum instead.
8. CPU watts read 0 unless the sensor script runs elevated. `ab_interleave.ps1` now starts it that way.
9. A run can fail before the flight (`script_camera_not_created`). Check the exit code and ignore that run.

## 5. Already tried: do not repeat without a new reason

| Idea | Result |
|---|---|
| DStorage shield on | worse: GPU use falls to 93%, about -0.6 fps |
| DStorage FIFO alone | neutral or worse |
| Shader packs: V7, official, V6 private, none | all within 0.26 fps; keep them for the visual fixes |
| Official fed-snapshot table against our SnapGather on V7 | table costs about 0.1 ms per frame of prep; fps the same |
| Heap send, finalsend "+88/+126 us" in V7 | the code compared is nearly identical to V6; most likely noise or layout |
| More wide workers (9), 10 recording workers | no gain or worse |
| Mips per-buffer lock, spin-trylock wrappers | no gain, reverted |
| `object-direct`, `heap-scatter`, `prelude-uploads` | worse, rejected |
| `heap-direct` | prep -1.35 ms, but +4% CPU load and no fps under the power cap |
| Plain stripe reads, deferred unread entries | neutral or worse |

The pattern: almost all of this trimmed the **submission step** (about 8 ms), and fps hardly moved.

## 6. Where to look next

Whole-process CPU profile, V6 CB6ACF80 at 960p with XeFG 2x (`RUN_LOG.md`, 12/22 session 4), package pinned at 144.9 W:

| Part | Share of the game's CPU |
|---|---|
| The game's own code | ~39% |
| Our exe | ~27% (some of the draw translation below is counted here) |
| Draw translation (`State::bind`, `stand`, `promoted_table_view_slot`, `stage_lists`...) | 14.6% |
| Windows kernel, including the tracing itself | ~11% |
| AMD driver + D3D12 | ~7% |
| Inflating streamed data | ~3% |
| Audio | ~2% |
| Our own counters (cardzones, tablefill) | ~1.5%; play has card times off |

- In the dense part clocks fall to 2.5-2.7 GHz and GPU use drops to 85-88%: the worst windows are held by CPU power.
- V5 used 6-7% less CPU per frame than an early V6 (night save, 12/21).
- Plan: profile V7, V6 and V5 on `fast-drive-short`, compare CPU time per frame by function on **all** threads,
  and fix the largest differences first. Judge by real fps in the bad windows and by **CPU joules per frame**
  (package W / real fps). Not proven yet: which functions make V7 heavier.

## 7. Frame-generation spacing, first results (V7 87CEEB65, 720p, short track)

"Split" is the time from the generated picture to the real one as a share of the pair; 50 is perfect.
"Late" = the real picture is held over 1.5x the usual time.

| Setup | Split p10 / p50 / p90 | Within 2 ms of half | Late | Real fps | Run |
|---|---|---|---|---|---|
| XeFG, own queue (play setting) | 43.0 / 49.2 / 71.0 | 78% | 16% | 35.2 | `20261223T164905Z-7401275e` |
| XeFG, own queue, repeat | 43.4 / 49.9 / 70.3 | 80% | 16% | 35.4 | `20261223T170106Z-997e1fa0` |
| XeFG, graphics queue | 44.5 / 49.7 / 66.6 | 83% | 12% | 34.0 | `20261223T165711Z-fcd8c9b2` |
| XeFG, own queue, tearing allowed | 40.8 / 48.8 / 59.5 | 69% | 13% | 35.2 | `20261223T165242Z-dd0abc06` |
| FSR frame generation | 25.4 / 39.6 / 46.0 | 30% | 7% | 31.3 | `20261223T165909Z-18f78c1b` |

- No setup dropped pictures. FSR is clearly worse here on both spacing and fps.
- The XeFG defect to fix: every few game frames the real picture is shown about 26 ms after the generated one
  instead of about 13 ms. It is sent 2-4 ms late then (0.5 ms normally), and the next game frame is longer (33 ms, not 26).
  It happens on both queues and with tearing allowed. Cause not known yet.

## 8. Log (append below)

**12/23 ~14:15, frame generation on or off (V7 87CEEB65, 720p, short track, one run each)**
- Off `20261223T170510Z-52289763`: 33.9 real fps, CPU 155 W, GPU 102 W at 94% load. On `20261223T170649Z-1e303f09`: 35.5 real fps, CPU 159 W, GPU 117 W at 94% load.
- So generating costs no real fps here. GPU load is high while its power is low, which points at waiting; not proven.
- **Trap: the short track runs partly on turbo budget.** The CPU package holds 155-162 W for most of it and drops towards 145 W only at the end; the full route settles at 145 W. Compare short runs only with short runs.

**12/23 ~14:20, CPU trace of the worst 12 s (short track, 14-26 s in), V7 87CEEB65 (no PGO) against V6 121B4579 (PGO)**
Runs `20261223T170917Z-e9f30dcc` / `20261223T171056Z-b7c2a9b7`, traces `victory-cache\xperf\trace1-*.etl`, full table `trace1-cost.txt`.
Tools: `ab_interleave.ps1 -Trace`, `victory-cache\scripts\xperf_frame_cost.py`, `xperf_title_hot.py`.

| CPU ms per game frame, all threads | V7 | V6 PGO | Difference |
|---|---|---|---|
| Whole process (18.6 / 17.8 cores busy) | 584 | 539 | +45 |
| Game threads (its own code is ~250 of it) | 345 | 335 | +10 |
| Recording threads `larp-list` | 149 | 120 | +29 |
| Streaming threads `dstorage` | 42 | 40 | +2 |
| Audio (`larp-apu`, XMA, dsp) | 24 | 22 | +2 |

- PGO is mixed into this: V6 has it and V7 does not, so +45 ms is **not** "V7 is heavier". Compare V7 with the non-PGO B43 for that.
- **The game's own code does not spin.** Its ~247 ms are spread over 45,000 addresses; the hottest 64 bytes are 0.6%. Do not look for a spin loop to patch.
- About 20 ms per frame of kernel time here is the tracing itself (stack walks).
- Some GPU queue was busy 99% of the traced time, so CPU savings alone may not raise fps in this stretch.

**12/23 ~14:30, what limits the worst stretch: not pixels (V7 87CEEB65, short track, one run each, minutes apart)**

| Internal resolution | Real fps | Median frame | GPU load | GPU W | Run |
|---|---|---|---|---|---|
| 848x480 | 36.4 | 26.1 ms | 82% | 111 | `20261223T171642Z-d5998994` |
| 1280x720 | 35.6 | 26.8 ms | 92% | 119 | `20261223T172002Z-2d164003` |
| 1712x960 | 33.4 | 28.6 ms | 96% | 130 | `20261223T171822Z-6f3114b5` |

- 4x the pixels costs 3 fps, and even 480p has 217 of 1640 frames under 30 fps. So lower resolution or shader work cannot reach the target here.
  This corrects the note above: a GPU queue being busy did not mean the GPU was the limit.
- In frames over 32 ms the log's `thin_wait_ms` averages 9-10 ms (submission waiting for the recording threads) and `prep_ms` 8-10 ms.
  That makes draw recording (`larp-list`) the first target, for frame time as well as for power.
- More or fewer translator threads (`LARP_THIN_THREADS` 6, 9, 10, 12) and `LARP_THIN_BACKGROUND_MAX=4` were already tried on V6 (`RUN_LOG.md` 1210, 1248, 1361-1401): no gain. Do not repeat; look at what the waits wait *for* (`LARP_THIN_TRACE_MS`).
- The submit thread sleeps 182 ms per second (5.7 ms per frame) in `thin::Recording::wait*` (V7 trace, `xperf_wait_overlap.py`). During those waits all 8 `larp-list` threads run 43% of the time (too much total work), and only 1 or 2 run 26% of the time (one long list holds the frame). Both need work: cheaper translation per draw, and no long tail.

**12/23 ~14:40, V7 against V6 with neither using PGO, and what the recording wait is made of**
- Trace of V6 B43 (no PGO) `20261223T172403Z-3592b294`: 590.7 CPU ms per frame at 31.85 fps in the traced window. V7 (no PGO): 584.2 at 31.92.
  `larp-list` 148 against 149, game threads 352 against 345. **V7 is not heavier than V6**; the gap to 121B4579 is PGO. Stop hunting V7-against-V6 differences.
- `LARP_THIN_TRACE_MS=4` run `20261223T172543Z-07430770` (V7), read with `bin\thin_waits.py`: 1208 submissions waited over 4 ms, p50 7.3, p90 12.9 ms.
  - The last list to finish is one very long list: about 96 chunks (~8,000 calls), 18.7 ms of translation on one thread (p50).
  - 13% of the waited time is submissions whose last list had one chunk over 4 ms (normal: 0.15 ms). Most of those chunks were burning CPU, not blocked.
- Those long chunks are `draw::State::run_heap_pass` (`crates/larp-gpu/src/draw.rs`), found with `xperf_long_calls.py`: the once-a-frame pass over the heap's buffer views.
  4.17 ms per game frame on one `larp-list` thread, inside whichever list comes first. Self 2.12 ms (index updates in `Picks`, then holding every copy on the list one by one),
  `HostHeap::make_from` 1.29 ms, dropping the old span snapshot 0.22 ms.
  Next step being tried: do the index updates ahead on an idle thread, so the pass itself only takes what changed last.

## 12/23 afternoon: why generated pictures are uneven (settled with a GPU queue trace)
- Trace: `ab_interleave.ps1 -GpuTrace` (5 s, GPU queues + thread switches), text with `xperf -a dumper`, read with
  `victory-cache\scripts\gpuq_flips.py`, `gpuq_window.py`, `gpuq_cadence.py`.
- CORRECTION to the notes above: the picture sent by the app's thread is the GENERATED one, shown as soon as the GPU finishes the frame and
  the ~4 ms interpolation. The REAL one is sent by XeSS's own presenter thread on a timer. Nothing blocks the real picture.
- That timer is steady (13.3-16.3 ms, p5-p95). The gap after it is not: it correlates 0.98 with the real frame's length.
  Real frames change by 4.9 ms (median) and 13.5 ms (p90) from one to the next, so do not look for a queue or tearing setting to fix it.
- Offline simulation on 5 recorded runs (`fg_buffer_sim.py`): hold finished frames up to 12 ms so they leave on a steady beat:
  within 2 ms of even 60% -> 89%, late 15.4% -> 2.6%, about 8 ms more delay on average. Code: `xefg/smooth.rs`, `LARP_XEFG_SMOOTH_MS=12`. Not yet tested in game.
- `cargo test -p larp-gpu --lib` compiles again (the merge had left 13 stale test errors; one test's fake buffer also crashed the whole test run).
- Log lines at debug level are compiled out of release builds: `LARP_LOG=...=debug` prints nothing.
- GPU idle time at 720p (`gpuq_idle.py`, 5.9 s of the short track, V7, FG 2x, 34.3 real fps): some queue is busy 95.5% of the time, graphics queue 88.7%; idle 1.3 ms per real frame.
  Sensors: 480p 82% load / 111 W / 36.4 fps, 720p 92% / 119 W / 35.6, 960p 96% / 130 W / 33.4; core clock 2.0-2.2 GHz in all.
  So at 480p the CPU is the limit, at 720p CPU and GPU are about level, at 960p mostly the GPU. The GPU is busy at full clock but at half its power: its work
  does not fill the chip. CPU cuts alone will not go far past ~36 fps at 720p; the GPU's frame needs cutting too.

## 12/23 evening: V7c (032F62F2), fast-drive-short, 720p, two runs each, alternated (`pace.py cab`)
| setup | real fps | pairs within 2 ms of even | late | real frame p95 / p99 ms | CPU W | CPU load | J/frame | GPU W |
|---|---|---|---|---|---|---|---|---|
| c0 both off | 35.6 / 35.3 | 81 / 77% | 16 / 18% | 37.6 / 44.3, 39.9 / 46.6 | 160 / 158 | 56 / 56% | 4.50 / 4.49 | 121 / 122 |
| c1 heap pass ahead | 35.2 / 35.7 | 78 / 80% | 17 / 16% | 39.0 / 46.2, 38.0 / 45.6 | 158 / 158 | 55 / 56% | 4.50 / 4.43 | 121 / 125 |
| c2 + steady beat 12 ms | 32.7 / 32.1 | 97 / 96% | 2 / 2% | 34.9 / 39.1, 36.5 / 42.0 | 157 / 157 | 52 / 53% | 4.81 / 4.88 | 115 / 116 |
- `LARP_HEAP_PASS_AHEAD`: NO GAIN, now off by default. The pass shrank (700 -> ~100 slots) but the lists then wait for the helper. Do not retry in this form.
- `LARP_XEFG_SMOOTH_MS=12`: evenness as simulated, slow frames shorter, but 3 real fps lost.
- Suspected cause of the loss: XeSS-FG's Present holds the submitting thread until the previous real picture went out: mean 8.5 ms, p95 18.6 ms a frame
  WITHOUT the beat (`gpuq_present_block.py`), longer with it. Next build: that call on its own thread, `LARP_XEFG_PRESENT_THREAD=1` (`xefg/behind.rs`).
- The log line "heap pass looked ahead per frame" of V7c reads about 5 times too high (its counter is reset only every ~5th report).

## 12/23 night: V7d (327E97DC), XeSS present call on its own thread, fast-drive-short 720p (`pace.py dab`)
| setup | real fps | within 2 ms of even | late | p95 / p99 ms | CPU W | load | J/frame | GPU W |
|---|---|---|---|---|---|---|---|---|
| d0 plain (one run + warm-up; run 1 crashed at start) | 35.4 (35.6) | 78 (80)% | 17 (15)% | 38.9 / 47.1 | 155 (160) | 55% | 4.37 (4.49) | 113 (121) |
| d1 `LARP_XEFG_PRESENT_THREAD=1` | 34.8 / 34.4 | 75 / 73% | 20 / 21% | 40.1 / 46.4, 41.4 / 48.9 | 160 / 157 | 55% | 4.59 / 4.56 | 117 / 116 |
| d2 + `LARP_XEFG_SMOOTH_MS=12` | 33.9 / 34.2 | 93 / 92% | 4 / 4% | 35.7 / 40.7, 34.8 / 40.3 | 156 / 158 | 55-56% | 4.61 / 4.61 | 117 / 119 |
- The present thread alone does not help (about 0.8 fps lower, more late pictures): leave it off by itself. With the beat it wins back about half of the beat's loss.
- Also fixed in V7d: `flush_sharded_batch` dropped reserved copies when upload memory ran out partway (since 4cee3be6).

## 12/23 night: full fast-drive (172 s), 720p, two runs each, alternated: V6 PGO against V7d (`pace.py full7d`, `where.py`)
| build | real fps | time under 30 fps | p95 / p99 ms | within 2 ms of even | late | CPU W / load | J/frame | GPU W / load |
|---|---|---|---|---|---|---|---|---|
| V6 PGO 121B4579 | 38.9 / 38.6 | 4.8 / 6.0% | 32.2 / 38.1, 32.7 / 38.5 | 90 / 89% | 8 / 8% | 145 / 55% | 3.72 / 3.75 | 125 / 123 W, 93 / 95% |
| V7d 327E97DC plain | 37.2 / 37.5 | 13.0 / 10.9% | 36.3 / 42.5, 35.4 / 41.4 | 84 / 86% | 13 / 11% | 145 / 56% | 3.90 / 3.86 | 123 / 121 W, 91 / 93% |
| V7d present thread + smooth 12 | 36.2 / 36.3 | 8.1 / 7.6% | 33.9 / 38.2, 33.8 / 38.0 | 95 / 95% | 3 / 3% | 145 / 55, 53% | 4.00 / 3.99 | 122 / 120 W, 98 / 93% |
- V6 PGO is still best for real fps: 1.4 fps over plain V7, which has no PGO; energy per frame 4% lower. Earlier trace: without PGO, V6 (B43) and V7 cost the same CPU.
- The beat makes 95% of pairs even and cuts time under 30 fps by a third against plain V7, for about 1.1 fps.
- Worst place stays 140-150 s (V6 34.0, V7 32.3, V7 + beat 30.9 real fps), then 100-120 s.
- One start crash (0x80000003 at larp-image+0x31f50, 5 s after launch) with V7d; same stack on 12/22 with 0.9.0-rc.4. 2 of 291 runs. Cause unknown.
- V7 work is in local commit b6077705 on `v7/stack`, not pushed. Next: V7 PGO build (about 4 h) and the GPU's own frame.

## 12/23 night: where V7's CPU goes (trace1-1-v7own, 584 ms CPU per game frame, worst 12 s, telemetry ON)
- The game's own code 247 ms (top 10 functions = 10%, top 100 = 35%: flat, no single function to rewrite). Its threads' other ~96 ms: Windows 30 (partly the tracing), our hooks 43 (safe reads 8.8 the largest), driver 4.
- Our threads 236 ms: draw translation ~110, AMD driver 25, **unzipping streamed data ~26**, audio ~20, D3D12 7.
- **Idle wakes are NOT the leak:** ~1,750 wakes a frame, but those under 20 us of work add up to ~4 ms. **Locks are not either:** all lock waits of the draw threads ~3 ms a frame, plus 7 ms waiting for the heap pass. Do not chase these.
- **Benchmarks carried telemetry that play does not:** `LARP_CARD_TIMES=1` runs `count_bind`, `count_transient`, `srv_seen`, `cardzones`, `tablefill` (~8 ms a frame), plus DRED, overlay and prep profile. manual.ps1 has them off. New configs `p*` in ab_interleave.ps1 match play.
- The cache of unzipped blocks (`inflate_cache.rs`, 4 GB) is capped at 16 x 4096 entries, so at 64 KB blocks `LARP_INFLATE_CACHE_MB` over 4096 has no effect without a code change. `LARP_INFLATE_STATS=1` logs its hits.
- Tools (victory-cache\scripts): `leaf_by_root.py`, `title_funcs.py` (game functions from the image's exception table), `hot_lines.py` (source lines), `wake_worth.py` (what wakes were worth, time blocked per lock).
- **Fair CPU numbers:** `game_cpu.py` runs with every ab_interleave run; `pace.py` prints CPU ms and real Mcycles per game frame of the game alone, and what other programs used. "Cycles" from Windows tick at a fixed 2.3 GHz here; the real clock is recorded separately.

## 12/23 night: benchmark telemetry, and the chain that decides the frame time
- **Test with play settings.** V7d (327E97DC), fast-drive-short 720p, 2 runs each: telemetry on (d0) 34.5/35.6 real fps, 533/516 game CPU ms per frame; off as in play (p0) 37.2/36.5, 487/506. Older results with telemetry on must not be compared with `p*` results.
- **No measurable gain, leave off:** `LARP_INFLATE_CACHE_MB=8192` 37.1/37.3; `LARP_RT_COLLECTOR_PREFETCH=1`+`LARP_FAST_SCAN_4D9D9F0=1` 37.2/36.9; `LARP_SUBRENDER_TARGETED_WAKE=1` 37.0/37.5. About 30% of unzip requests are cache hits.
- **Critical chain** (trace crit1-1-p0, `trace_pack.py` + `critical_path.py`: walks back from each present through whoever woke whom; 477 marks over 15.3 s). Approximate, since many short runs hold no sample and there may be more than one mark per game frame: compare shares, not absolute ms. The game's own threads are ~23.6 of 32.1 ms; the 8 most-loaded job workers alone ~15.4. larp-list (draw translation) is only 1.8, unzipping under 0.4, waiting for a free core 0.55, GPU/timer/disk waits ~4.6.
- So cutting draw translation or unzipping mostly saves power, not frame time directly. Speeding up the job workers (game functions under rva 221c1f0 / 2215ea0; 2570310, 63cd0, 4eaa040) is what shortens frames.
- CPMINCORES is still 100 (no parked cores). `pool_share.py` measures whether workers share a core with another thread.

## 12/23 ~18:50: what was tried after V7c, and where to look (fast-drive-short, 720p, frame gen 2x)
- **Read A/B runs from second 10 of the drive on** (`bin\timeline.py <tag>`), and list freezes separately: a freeze in the first seconds moved the average of whole runs.
  In every run fps dips to 30-35 at seconds 10-17 of the drive: that is the place, not the build.
- Job workers of our own for the game's jobs: REJECTED (patch kept: `@WORK@/old\v7-job-workers-REJECTED-20261223.patch`).
- On-disk store of unzipped blocks, 20 GB: about 3.4% less CPU, same fps. Its file is 13 GB; drive D: has little room left.
- 2 MB memory pages for our allocator through mimalloc's own switch (`MIMALLOC_ALLOW_LARGE_OS_PAGES=1`, V7f, two runs each):
  37.4 / 37.1 fps after 10 s against 36.4 / 36.5, CPU 158 / 156 W against 161 / 158, load 54% against 58 / 57%, busiest thread 69 / 74% against 75%.
  But one freeze per run (4.3 s and 1.9 s), probably Windows collecting free 2 MB blocks. Being tested instead: one block taken at startup (`LARP_LARGE_HEAP_MB`).
- Bug fixed in `pieces.rs` `give()`: the joined free run's length left out its left neighbour, so room was understated.
- The draws of the frame can not simply be merged: about 5,000-5,700 indirect draws per frame follow one another with nothing between them,
  but the title fills a new descriptor table for almost every one (12,300 fills per frame).
- Other repositories: GitHub copies are blocked (DMCA). Live: https://git.vodka.build/skuza/vodka (official, 0.9.2) and https://git.larpcity.xyz/larpcity/larp
  (local mirror `larpcity-live.git`, fetched 12/23 18:47). Not in our tree, worth reading: #726 (repeated reads of the same views while recording), #722 (lock-free slots
  for the title's reads), #767, #759, #787, #725 (exact replacements for five shaders; 8bbcbda6008eaa37 costs us 0.43 ms). #729's narrow buffer waits are off on AMD there too.
- **Shader and GPU work is postponed, not dropped** (user, 12/23): "resolution and shaders recover little" is true at 720p only, where the CPU holds the frame.
  GPU load is 82% at 480p, 92% at 720p and 96% at 960p, so at 1080p or with the PS5 Pro profile the GPU becomes the limit. Keep the replacement shaders and
  the register-pressure work, and test them at those settings once the CPU side is through.

## 12/23 ~19:25: V7g (A5EC3007), fast-drive-short 720p, two runs each, alternated (tag kn1), fps from second 10 on
| setup | real fps | <30 fps share | CPU W / load / busiest thread | game CPU ms per frame |
|---|---|---|---|---|
| g8 plain | 37.3 / 36.6 | 13.1 / 15.7% | 158 / 56% / 75%, 158 / 57% / 75% | 488 / 497 |
| gh `LARP_LARGE_HEAP_MB=6144` | 36.7 / 37.1 | 15.7 / 12.1% | 157 / 58% / 77%, 157 / 56% / 75% | 502 / 481 |
| gl `LARP_LARGE_CODE_PAGES=1` | 34.8 / 35.1 | 15.4 / 13.4% | 158 / 57% / 73%, 158 / 57% / 73% | 515 / 504 |
| gc unzip cache 12 GB + disk store 20 GB | 36.2 / 37.2 | 17.1 / 13.5% | 158 / 56% / 76%, 157 / 55% / 76% | 493 / 481 |
| ga all three | 35.2 / 35.1 | 14.8 / 14.9% | 158 / 54% / 71%, 158 / 53% / 73% | 482 / 480 |
| w8 = V7f plain (one run) | 36.2 | 16.3% | 158 / 56% / 76% | 503 |
- **Game code on 2 MB pages: REJECTED, 2 fps slower both times** (this processor's first-level code address cache has 8 entries for 2 MB pages, 128 for 4 KB).
- **Our allocator on 2 MB pages: no gain.** The ~3% of the V7f test (m8) did not repeat. Keep off. No freezes when the memory is taken at startup.
- **Bigger unzip cache + disk store: no gain in fps**, at most 1-2% less CPU. Keep off, disk D: is nearly full.
- GPU waits (`LARP_CARD_TIMES=1`, build v7y 701CB3EC, run `20261223T220046Z-c09515ca`): about 950-990 barrier calls per frame. GPU time per frame by class: compute 10.3-11.1 ms,
  draws 6.0-7.3, our own passes 4.0-4.3. Our layer records ~33 pairs of "wait for everything" around ~33 copies per frame; `VODKA_SCOPED_BARRIERS=1` narrows them (being tested).
- The title asks for its general heap and two like it (1,172 + 563 + 596 MB, XMem flags 0x183) in 2 MB pages; the host gives 4 KB pages so that writes can be watched. Being tested: `LARP_LARGE_TITLE_HEAPS=1`.

## 12/23 ~20:00: the game's own threads mostly wait for RAM (read this before looking for hot functions again)
- Game heaps on 2 MB pages (`LARP_LARGE_TITLE_HEAPS=1`, quick build v7y 0BBD830A, tag kp1, fps from second 10 on): 34.3 / 35.0 against 34.4 / 34.4 (first run 33.3, warm-up),
  CPU 156 / 157 W against 158 / 158, load 58 / 58% against 58 / 57%, busiest thread 69 / 70% against 72 / 73%, game 1,585 / 1,571 against 1,597 / 1,592 Mcycles per frame.
  About 1%, inside the noise. Bytes copied for the GPU did not change (0.3 MB per frame).
- `VODKA_SCOPED_BARRIERS=1` (V7g, tag kp1): 36.7 / 37.0 against 37.1. No gain. CPU 158 / 158 W, load 57 / 55%, busiest 75 / 76%.
- **Processor counters** (V7g, fast-drive-short, `bin\pmc_at_flight.ps1` + `victory-cache\scripts\pmc_threads.py`, run kq3-1-g8):
  game threads 0.64 instructions per cycle, 61% of all cycles of the game process, 6.0 last-level-cache misses and 3.7 branch misses per 1,000 instructions;
  larp-list 0.91 / 2.1 / 2.7; dstorage 1.21 / 0.9 / 6.2. This Windows gives two counters at a time; the `*Fixed` ones do not record (use `strict` to see it).
- RAM latency here (pointer chase, 1 GB, 4 KB pages): 113 ns alone, 127 ns with 17 other threads chasing, 178 ns with 35.
  122 M misses per second x 115-130 ns is more than the game threads' whole run time, so memory waits could be most of it. This is an upper limit:
  waits overlap, and the counter also counts lines the processor fetched ahead by itself.
- **Where the misses are** (`bin\miss_at_flight.ps1` + `miss_where.py` / `ours_lines.py`, run kq4-1-g8, 117,876 samples): 57% game image, 27% our exe, 5% vcruntime (copies), 4% AMD driver.
  Flat: the 60 worst game functions hold 27%, the 100 worst instructions 13%. In our exe the worst is audio reverb (`dsp::run`, 1.6%), then `stand` 1.5%, `bind` 1.3%.
  So prefetches patched into the game can not carry it. Sampling by address works again (an older note says it fails on this PC).

## 12/23 ~21:45: repeated work removed (V7h 585429AD), all on by default
- **How small gains are seen:** `bin\prof_at_flight.ps1 -Labels <tag-i-cfg,...>` samples every 0.25 ms without stacks; `victory-cache\scripts\func_compare.py`
  gives CPU ms per function and frame. It resolves ~0.05 ms per function, where fps cannot show under ~3%. Prove each rewrite off-game first.
- **Audio, XMA:** 93-94% of frames had been decoded before. Kept now (`LARP_XMA_CACHE_MB`, 0 = off). `LARP_XMA_CACHE_VERIFY=1` in game: 786,432 of 786,432 compared the same.
- **Reverb:** 69 -> 36 us a block at 90 partitions (`LARP_DSP_TAIL=0` = as before). The title's own 35 long responses: difference -80 dB or lower.
- **Title cuts** (`LARP_TITLE_CUTS`, all on, 0 = off): title CPU 241.0 -> 230.4 ms a frame (kx1). Prefetching in the job loop (0x40) cost more than it saved and is gone; the loop takes up to 8 jobs at once instead (0x200).
- Quick build v7y 2F0CD743, tag ky1, 720p, all on (ye) against all off (yn): fps from second 10 on 33.9 / 35.2 against 33.4 / 34.0 (first run ye was traced, not counted);
  game 534 / 520 against 562 / 546 CPU ms a frame, 1,559 / 1,528 against 1,630 / 1,591 Mcycles; CPU 157 / 156 against 155 / 156 W, load 60 / 58 against 61 / 59%, busiest 72 / 72 against 73 / 73%.
- Cuts 0x1ff + XMA alone (kx1, v7y 1EE333DA): 34.9 / 34.6 against 35.0 / 34.5 fps; 523 / 529 against 537 / 544 CPU ms a frame; 156 / 156 against 156 / 157 W, load 57 / 57 against 57 / 58%, busiest 72 / 72 against 73 / 74%.
- **Unzip cache:** 12 GB by default at 48 GB of RAM or more, and blocks stay when the game closes a file (they were dropped). `LARP_INFLATE_STATS=1` counts blocks unzipped again, by cause. NOT yet measured in game.
- The Bink video decoder (`larp-image-cb71456919aada87.dll`) varies 1-5 ms a frame between runs: leave it out when comparing totals.
- **No single fix in:** `Mutex::lock` (0.3% over some 100 callers, not contended) and memory copies in vcruntime (1.2%, largest caller `bind` with 11% of it).
- No gain, off: holding graphics for the copy queue (`LARP_COPY_WAIT_SPIN_US`, 34.6 / 34.3 against 34.5 / 34.1), thread placement bg3 (at best +0.2 fps).
- RAM here is DDR4-2133 CL12, at its limit: do not suggest timings.
- `bin\manual.ps1` starts V7 now (the V6 one is `manual-v6.ps1`): it copies the saves, puts V7 in place of `larp-134-v6.exe` and puts 121B4579 back at the end.

## 2026-12-24 ~00:35-02:10 local: V7 threads, async compute, worker wake-up, table store, frame delay (720p, fast-drive-short)

Source: `vodka077v5` branch `v7/stack`, local commit 03a041e3 (not pushed). Play build unchanged (v7h 585429AD). v6 exe back to 121B4579 after every batch.
Each number is the mean of two drives unless said. Judge small gains by CPU ms and Mcycles of the game alone (`bin\pace.py <tag>`).

| Setting (tag) | real fps | CPU ms/frame | Mcycles/frame | CPU W | load | busiest thread |
|---|---|---|---|---|---|---|
| 8 translators, normal (kh1) | 35.4 | 518 | 1560 | 160 | 57% | 73% |
| translators off, `LARP_DEFER_LISTS=0` (kh1) | 24.7 | 531 | 1626 | 145 | 41% | 68% |
| 4, `LARP_THIN_THREADS=4` (kh1) | 31.7 | 479 | 1479 (one drive) | 154 | 47% | 91% larp-list |
| 12 (kh1) | 35.5 | 529 | 1571 | 157 | 58% | 72% |
| normal, 4 drives (ki1, kj1; store off) | 36.1 | 513 | 1533 | 158 | 56% | 73% |
| 6 translators (ki1) | 35.4 | 499 | 1498 | 158 | 54% | 76% larp-list |
| 8 that do not spin, `LARP_THIN_SPIN_US=0` (ki1) | 35.6 | 518 | 1540 | 157 | 56% | 72% |
| `LARP_JOIN_WAKE=1` (ki1) | 36.0 | 509 | 1516 | 157 | 56% | 73% |
| title's 5 recorders + its async compute, `LARP_SUBRENDER_WORKERS=5` (kj1) | 33.9 | 519 | 1556 | 157 | 55% | 68% |
| the same 5, compute on the graphics queue, `+LARP_ASYNC_COMPUTE=0` (kj1) | 33.2 | 529 | 1570 (one drive) | 157 | 55% | 68% |

- **All V7 cuts on against off (ke1):** 35.3 against 34.3 fps, 1,544 against 1,622 Mcycles, 156 against 157 W, load 56 against 60%, busiest 72 / 72%.
- **Table store (`LARP_TRANSIENT_TABLE_CACHE`):** found 4.3% of the lists built; 506 against 514 CPU ms without it (kg1). OFF by default now.
- **Deferral stays:** without it fps falls by a third and a frame costs no less. More than 8 recorders: the title's slot mask is a byte, and our tables have room for 10.
- **`LARP_JOIN_WAKE`** (larp-more-better's, GPL): -1% at most, within the spread of the drives; being repeated as tag kl1. Off by default.
- **Frame delay (`LARP_DELAY_STATS=1`):** tick to first picture 85.5 ms. `LARP_TICK_LATE_US=auto` found nothing to take (0 ms); `LARP_XEFG_SMOOTH_LEAD=20` 84 ms but more late frames. Both off.
- **Wrongly guessed branches (kf1, BranchMispredictions):** 44.5% in our exe (unzip about 14.5% of all), 38% in the title; about 4% of a frame by estimate. New: `victory-cache\scripts\miss_ours.py`.
- **Lists built per frame (kg1-1-gq, probe):** about 9,500 of transient tables, 6,300 from the list before; 25,400 of 88,600 entries carried. Next: count why the others are not.
- **LMB 0.8.1 (video, 417 against Vodka's 506 CPU ms on a 5800X):** source read; no code found that hides more objects, its occlusion port does the title's own check in quicker instructions.
- **Script traps:** `logs\ab-interleave.txt` mixes UTF-16 and ASCII: strip NULs from bytes, `Get-Content` cannot match it. PowerShell `-match 'FAILED'` also matches "0 failed": use `-cmatch`.

## 2026-12-24 ~02:10-03:25 local: compilers for the C parts, sound filters, frame generation off (720p, fast-drive-short)

Source: `vodka077v5` branch `v7/stack`, local commit 2145c7e4 (not pushed). Play build unchanged (v7h 585429AD).

- **`LARP_JOIN_WAKE`, final (kl1, four drives each):** 35.8 against 36.1 fps, 508 against 509 CPU ms, 158 / 157 W, load 56 / 56%, busiest 71 / 73%. No gain: stays off.
- **The C parts were built by cl.exe.** clang-cl is not on PATH here, so Opus fell back to cl.exe without a word; libdeflate never asked for it.
  Both ask now and warn if it is missing; the build scripts put `C:\Program Files\LLVM\bin` on PATH and set `CC_PREFER_CLANG_CL_OVER_MSVC=1` (mimalloc, D3D12MA).
  Drives, clang (z1) against cl.exe (zm), four each, tag kn1: **1,511 against 1,529 Mcycles**, 506 against 511 CPU ms, 35.9 / 35.9 fps, 158 / 158 W, load 56 / 56%, busiest 72 / 72%.
- **Unzipping, 542 of the title's own streams** (`LARP_INFLATE_SAVE=<folder>`; bytes compared): clang 2-4% less time alone on a core, 12% beside a busy hyperthread.
  20 more settings (O3, haswell, GS-, LTO, unroll, alignment, cmov, trained on half the streams): none beyond 1.5%. Smaller tables 1.5% beside a busy hyperthread only. Do not repeat.
- **Opus benchmark:** clang 10% less time, the same sound to the bit; O3, haswell, unroll, alignment add nothing; fused multiply-add 4% more, other rounding: not taken.
- **Sound engine's filters** (title cuts 0x10000): 902 -> 442 and 533 -> 267 ns a call, as near to the exact answer as the title's own. One point in 16+ triangles (0x20000): 307 -> 176 ns at 64.
- **Frame generation off (lf1, `LARP_XESS_FG=0`):** 33.5 fps against 35.6 with it, 1,532 against 1,510 Mcycles, 156 / 157 W, load 53 / 55%, busiest 67 / 70%.
  So the 10-15 ms that XeSS holds the sending thread in slow frames is spare time, not the cause.
- **CPU by module (lp1, 521 ms a frame):** title 217, ours 208, kernel 27, AMD driver 26, vcruntime copies 14, ntdll 6, D3D12Core 6. (`victory-cache\scripts\module_split.py`)
- **Copies of title memory** (`larp_read_in_place`, 9.7 ms): `shadow::fill` 3.3, `heapfeed::written` 4.1 (write-backs and released pages), `pieces::go_up` 1.2.
- **Trap:** `xperf_callers.py` counts the stacks of waits as CPU time; use `stack_under.py` (only the samples' own stacks).

## 2026-12-24 ~03:25-05:30 local: list cut, unused switches, clang allocator, profile-guided V7 (720p, fast-drive-short)

Source: `vodka077v5` branch `v7/stack`, local commit 58b43949 (not pushed). Play build unchanged (v7h 585429AD). v6 exe back to 121B4579 after every batch.

| Setting (tag) | drives | real fps | slowest 5% ms | time <30 fps | CPU ms/frame | CPU W | load | busiest |
|---|---|---|---|---|---|---|---|---|
| quick build, lists whole (ls3 z1) | 2 | 36.7 | 37.6 | 17% | 497 | 158 | 55% | 74% |
| `LARP_LIST_SPLIT=40` (ls3 cut40) | 2 | 37.5 | 35.2 | 10.8% | 499 | 159 | 56% | 74% |
| `LARP_LIST_SPLIT=24` (ls3 cut24) | 2 | 37.4 | 34.9 | 10.6% | 507 | 160 | 57% | 76% |
| play build v7h, fat LTO, no PGO (pu1 h8) | 2 | 37.9 | 35.0 | 10.2% | 476 | 157 | 55% | 75% |
| 58b43949, PGO + thin LTO, 56B69B2E (pu1 pg) | 2 | 38.5 | 32.8 | 6.1% | 471 | 159 | 55% | 76% |

- **List cut (new, on by default at 40 chunks):** the last list of a frame was ~8,000 calls translated by one thread for ~19 ms while the
  submission waited. The front now notes what the title has set and ends the recording every 40 chunks; the next one starts with those sets.
  Code: `crates/larp-gpu/src/list/thin/split.rs`. 7-10 cuts a frame. Never after an outside call, an upload block or inside a query.
  Still pictures at 8 moments match the old way (`drive_shots.ps1`); motion not inspected.
- **`LARP_TEXTURE_ASYNC_UPLOAD`** (sw1, 3 drives each): 36.3 against 36.0 fps, 501 against 505 CPU ms. On by default now.
- **`LARP_CARRIERS=1`** (sw1, 3 each): 214 lists become 71, CPU -1%, but 35.4 against 36.0 fps. Off. With `LARP_DEFER_CLOSE=1`: 35.1. Off.
- **`LARP_SAFECOPY_COMPACT=1;LARP_STRIPED_SWEEP=1`** (sw1): no difference. Off.
- **C code incl. mimalloc built with clang (am1):** no difference in game (516 against 514 CPU ms). Kept; costs nothing.
- **4K out, 1080p inside (sw1 k4):** 30.3 fps, CPU 152 W 47%, card 152 W 94%. The card is busy 29-31 ms a frame (kq): compute 13.3, draws 10.2, our layer 6.6 (ray-tracing builds 2.6, FSR 1.6), gaps between lists 3.5.
- **Quick builds (LTO off) cost about 6% CPU** against the play build of older source: compare a quick build only with a quick build.
- **PGO in minutes:** `victory-cache\scripts\pgo_quick.ps1 -Step gen`, one drive with setting `gn` on `fast-drive`, `-Step merge`,
  `-Step use -Lto thin -Units 1` (10 min 22 s). Profile kept in `@WORK@\pgo\v7`. The instrumented exe needs feature `pgo-flush`
  (the script sets it): the title ends without the exit hook and nothing would be written.
- **larp-more-better 0.8.1 exe:** loses the graphics device at the start of the drive here, with and without our replacement shaders. Not comparable by drive.
- **Traps:** a setting name already in `ab_interleave.ps1` silently ran an older exe (batch ls1: p2/p3 are v7d, NOT the list cut; ignore them for that).
  The log line of each drive now ends with the exe and its hash: check it. Analysis scripts beside a drive add ~5% to its CPU ms: leave the PC alone.

## 2026-12-24 ~05:30-08:25 local: 4K tests, slow frames, submit ahead, large game heaps (fast-drive-short)

Source: `vodka077v5` branch `v7/stack`, local commit 8baec5b2 (not pushed). Play build unchanged (v7h 585429AD). v6 exe back to 121B4579 after every batch.
Test exe `larp-134-v7fat.exe` 45DB28D6 (58b43949, profile-guided, fat LTO) unless said.

| 720p setting (tags) | drives | real fps | CPU ms/frame | CPU W | load | busiest |
|---|---|---|---|---|---|---|
| fat (ah1, sa1, pf1) | 4 | 38.5 | 464 | 158 | 54% | 75% |
| `LARP_SUBMIT_AHEAD=1` (sa1, sa2, pf1, bh1, bh2) | 7 | 38.6 | 459 | 159 | 54% | 75% |
| + `LARP_LARGE_TITLE_HEAPS=1`, two of three heaps (bh1) | 2 | 38.8 | 449 | 159 | 53% | 73% |
| + `LARP_THIN_THREADS=6` (bh1, bh2) | 3 | 38.2 | 453 | 158 | 52% | 75% |
| + `LARP_THIN_THREADS=10` (sa2) | 2 | 38.4 | 474 | 158 | 55% | 75% |
| + `LARP_JOIN_WAKE=1` (sa2) | 2 | 38.6 | 466 | 160 | 54% | 76% |
| `LARP_HEAP_PASS_AHEAD=1` (ah1) | 3 | 38.1 | 474 | 158 | 55% | 76% |
| `LARP_SWAPCHAIN_BUFFERS=4` (sa1) | 2 | 38.4 | 469 | 158 | 55% | 76% |
| quick build 05C5217B, all three heaps large (hp1) | 3 | 37.6 | 489 | 158 | 56% | 71% |
| the same, `LARP_LARGE_TITLE_HEAPS=0` (hp1) | 2 | 37.5 | 495 | 158 | 57% | 75% |

- **On by default now:** `LARP_SUBMIT_AHEAD`, `LARP_LARGE_TITLE_HEAPS` (falls back to 4 KB pages when Windows refuses). The third heap missed out only because it ends on an odd MB.
- One drive with large heaps (bh2-3) ended at its start with the benchmark's own `script_camera_not_created`; the game had not crashed. Two earlier drives without large heaps show the same error.
- **4K out, 1080p inside:** 30.5-30.8 fps whatever is set; card 94-98% busy at 154-156 W, 2.2 GHz; CPU 147 W, 43%, busiest 60%. No gain from `VODKA_SCOPED_BARRIERS`,
  `LARP_RT_FAST_TRACE=0`, `LARP_CLAMP_HOIST=1` (gc1), `LARP_SUBMIT_AHEAD` (sa3). XeSS frame generation costs 3.4 fps there (34.0 without). FSR frame generation is worse (30.4 fps, 36% evenly spaced).
- **Slow frames (sf1):** the wait for the last list fell from 7.3 to 4.4 ms (half of the frames) since the cut. What is left is one chunk of ~5 ms, `State::run_heap_pass`, mostly `catch_up`.
- **Unzipping (uz1, `LARP_INFLATE_STATS=1`):** no block was unzipped a second time in a drive; 40-50% of the requests in the drive are new data. The cache has nothing more to give.
- **Views fetched ahead** (prefetch of staged entries for promoted views, va1): 37.2 / 37.2 fps, 499 / 498 CPU ms. No gain, removed.
- **Where a frame's CPU goes now (pf1):** game 210-213 ms, ours 174-177, kernel 25-27, AMD driver 24, vcruntime copies 12. Ours: `bind` 16.7, unzip 14.7, `stand` 10.6, `promoted_table_view_slot` 8.2, `stage_lists` 5.1, `list_entry` 4.2; flat below.
- **Tools:** `line_top.py` looks lines up on 30 threads; set `ADDRS=30000` for a fat LTO pdb (43 s instead of hours). `asm_top.py` on a fat LTO exe takes over 10 minutes: use a quick build for it.
- **Disk:** D: was down to 7 GB. The big trace dumps in `victory-cache\xperf` are compressed in place (NTFS, still readable); nothing deleted.
- Unit tests must be built with `CARGO_PROFILE_RELEASE_LTO=off` and 16 units (5 min); without that they take the fat LTO profile.

## 2026-12-24 ~08:10-09:25 local: queued present, image data in large pages, final V7 build 375929C1 (fast-drive-short)

Source: `vodka077v5` branch `v7/stack`, local commit f2000760 (not pushed). Build: `bin\larp-134-v7fin.exe` = **375929C1** (profile of 58b43949, fat LTO, one unit, native; 12 min, 0 hardware errors; pdb in `victory-cache\xperf\pdb-v7fin-375929C1`).
NOT the default of `manual.ps1` yet: that is still v7h 585429AD. v6 exe back to 121B4579.

| Build and track (tag) | drives | real fps | slowest 5% ms | time <30 fps | CPU ms/frame | CPU W | load | busiest |
|---|---|---|---|---|---|---|---|---|
| **375929C1**, 720p short (fn1) | 3 | 38.8 | 32.7 | 6.2% | 450 | 157 | 53% | 72% |
| play build 585429AD, 720p short (fn1) | 2 | 37.8 | 35.1 | 10.6% | 474 | 158 | 55% | 75% |
| **375929C1**, 720p full fast-drive (fl1) | 1 | 40.4 | 30.9 | 3.5% | 407 | 145 | 53% | 66% |
| play build 585429AD, 720p full fast-drive (fl1) | 1 | 39.7 | 32.8 | 6.5% | 422 | 145 | 54% | 70% |
| **375929C1**, 4K out, 1080p inside, short (fk4) | 2 | 30.5 | 38.5 | 35% | 446 | 145 | 42% | 56% |

- Generated pictures, full drive: within 2 ms of half the real frame time: 72% of them (play build 68%); shown 80.8 a second.
- **`LARP_LARGE_CODE_PAGES=data` (new, on by default):** the game image's 66 MB of data in 2 MB pages, its code left in 4 KB ones. Quick builds, 5 drives each (hd1, hd2): 38.0 against 37.8 fps, 483 against 487 CPU ms. `=1` moves the code too and is 2 fps slower; `0` off.
- **`LARP_PRESENT_AHEAD=1` (branch `v7/present-ahead`, not in the build):** the present queued behind the submissions. The game's thread waits 0.1 ms there in place of 13-15 ms, and the frame rate is the same (37.6 against 37.5; with XeSS's present on its own thread 37.8; without frame generation 37.9).
  So at 720p the game's own chain of jobs sets the pace, not our submission thread. Do not look for more in present, prep or the translators.
- **The game's hot spots:** read `258b150`, `35a3b80`, `4d9c460`, `1cd7bf0`, `33cc0`, `23e01c0`: all wait for one cold address, but for `23e01c0` (boxes against planes, already 4 at once, 1.6 ms).
- **Picture check:** 7 pairs of moments, the new build against the play build, and two bursts of 6 pictures 50 ms apart: nothing missing, no flicker (`drive_shots.ps1 -Burst 6`).
- **Trap:** a build reads the sources as it goes. Build from the separate checkout `runners\vodka077v5-build` and edit in `vodka077v5`.

- **LLVM linker (ld1; same source, `-Clinker=lld-link`, 1DD58C75):** 39.0 against 39.05 fps, 445 against 444 CPU ms (3 and 2 drives). No gain, not used.
- **Disk store of unpacked data:** holds only 478 MB in V6's cache. It leaves 16 GB of the drive free and D: had 7-20 GB, so yesterday's test of it (tag g, setting gc) may have stored little. Repeat with room.

## 2026-12-24 10:00-10:57 local: 4K shaders, registers, unpacked data on the SSD (exe 375929C1)

- **larp #725's replacements (four shaders not in our pack), 4K (rp1):** 8bbcbda6 takes 0.7-1.7 ms a frame with it against 0.2-0.8 with our translation; 29.0 / 29.5 fps against 29.8 / 29.6. Not taken. (Test pack: `bin\shader-replace-v7x`.)
- **Registers of the timed compute shaders** (`victory-cache\scripts\spill_rank.py`, `profile_sweep.py`; offline translation is byte for byte what the game runs): none of those measured writes registers to memory.
  8bbcbda6 is at 144 (console 141); the 253 of the old saved copy (12/05) is history. 21 profiles over 25 programs: only d894b34b gains waves, 86 -> 64 registers (11 -> 16 waves).
- **d894b34b80070ea1 = BalancedWide:** 0.44-0.58 -> under 0.17 ms a frame in the last part of the 4K drive (pr1, two drives each); fps the same within noise (30.3 / 30.1 against 29.9 / 30.2). Validator passes, pictures the same. In source `v7/stack` 0da84f0e, NOT in an exe yet; until then `LARP_SHADER_PROFILES=d894b34b80070ea1=BalancedWide` (first start checks the shaders again, about 2 minutes).
  Not shadow-tested. The RDNA 2 table of checked translations was already out of step with our private changes; regenerate before any release.
- **GI a53a7977 = AggressiveRemat:** no difference on this night drive (0.17-1.05 ms both).
- **Green picture at the road sign:** the camera flies through a sign; one shown picture mixes sign and road, gone within 50 ms. The default shaders do the same.
- **Unpacked data kept on the SSD (zs1, 4 GB store, already full at the first drive):** 39.4 / 38.8 / 38.6 fps against 38.9; 442 / 449 / 449 CPU ms against 452. No gain. This corrects the note above that the earlier test may have lacked room.
- Pixel shaders were not measured: rga refuses them without their pipeline's formats.
- **Deleted (user's yes):** caches of V1-V4, Larp, Larp-amd124, Larp-amd2; old traces, PIX captures and shader dumps in `victory-cache`. 136 GB free after. Kept: `pf1-*`, `shaders-v2`, pdb folders.

## 2026-12-24 10:57 to 12:55: new build, shader validation, what the uploads really carry

- **larp-134-v7fn2.exe ADACA1F2** (v7/stack 0da84f0e, PGO, fat LTO, 12m52s, 0 WHEA): V7 with d894b34b on fewer registers. Candidate for the play default.
- **Shader d894b34b80070ea1 validated.** It is a water-ripple simulation, so its output is empty on streets.
  - In the game (`LARP_SHADOW`, V4 shadow test ported to V7 on worktree vodka077v5-shadow): SAME every time at night, noon, overcast and on the coast, but always with an empty output; the control program fd465200 SAME with content every time.
  - Off the game (`victory-cache\scripts\dxilcmp\cmp_d894.cpp`, runs both translations on the RX 6800 with made-up inputs): 67,108,864 points, 77.7% not zero, 5 differ, each by the last bit of a 16-bit float.
  - Tracks added for the bench (zones): fast-drive-day (noon), fast-drive-overcast (noon), fast-drive-fog (night). Virage knows only sunny, overcast, fog; no rain.
- **Copy waits at 4K.** cw1, spinning 2 ms on the sending thread: copy wait 1.51 -> 0.92 ms, fps 29.5 against 30.2, pacing worse. Moves the wait, does not remove it.
- **Early copies with work in the air** (`LARP_HEAP_EARLY_IDLE=2`, + `LARP_OWNED_EARLY=1`), 4K, ec1 and ec2: copy wait 1.5 -> 1.0-1.2 ms, after the present's copy 1.1 -> 0.7; card total 30.5 -> 30.9; fps the same (29.8 against 29.9); evenly spaced frames 84-88% against 79-81%; CPU +10 to +25 ms a frame. The waits fall but the copies slow what runs beside them: fewer bytes first, then earlier. Kept, off.
- **What the fed graphics heap sends** (diagnostics build, `LARP_HEAP_CHECK=1`, counts per frame): about 32 MB, 73% of it bytes the card already held.
  - Transient pages at release 14.7 MB, 10.5 of them unchanged: whole 128 KB pages went up though a context fills them from the top down and leaves most early. `LARP_TRANSIENT_USED=1` hooks the four places where a context leaves its page (title+0x49b0, +0x31b90, +0x4daa110, +0x4fb3b70) and sends from the cursor: **14.7 -> 5 MB**. Heap check: same notes as without, none in the transient pool.
  - Two write-backs over 1 MB (frame heaps), 16-18 MB, 85% unchanged: `LARP_HEAP_UNCHANGED=1` compares with what was last sent and sends the runs that differ. Offline 1.59 ms against 0.89 ms for a plain copy into ordinary memory, 9.4 MB block, 15% changed.
- Commit 8e1d4ea5 (v7/stack, local). All switches off by default until measured.
- "Card busy 98%" in the sensors counts waiting in a queue as busy; judge the card by `cardsum.py` / `carddiff.py` (LARP_CARD_TIMES), not by load.
- Mistake to avoid: do not reuse a bench tag, and wait on the full label (`^pu1-4-p4 `), or two drives start together.

## 2026-12-24 12:55 to 13:40: the upload cuts measured; what the buffers carry

- **Play build switched** (user's yes): `manual.ps1` default is larp-134-v7fn2.exe ADACA1F2 (was larp-134-v7h.exe 585429AD). Copy of the old script: `@WORK@/old\manual-before-v7fn2-20261224.ps1`; exe archived `@WORK@/old\larp-134-v7fn2-ADACA1F2.exe`. Check drives (nb1): 720p 39.5 fps, 4.7% below 30, 438 CPU ms, 158 W / 53% / busiest 72%; 4K 30.4 fps, 36.1%, 440 ms, 145 W / 41% / 56%; no ERROR.
- **Written part of transient pages** (pu1, 4K, two drives against one): 29.8 / 30.0 against 29.7 fps, 501 / 501 against 517 CPU ms, 42-45% against 48% below 30.
- **Both heap cuts** (nb1, 4K): 30.2 / 30.2 against 29.7 / 29.8 fps; below 30: 38 / 38% against 47 / 46%; evenly spaced 83 / 85% against 79 / 76%; CPU 516 / 507 against 508 / 498 ms, 153 W / 47-48% / 57% against 152 W / 46% / 57%. Copy wait 1.17-1.19 against 1.60-1.71 ms. Heap uploads 35 -> 12 MB a frame (the big write-backs 17 -> 4 MB in 50-76 copies). On by default from 19faee25.
- With early copies on top (`nbe4`): 29.9 / 30.2 fps, copy wait 0.93-1.09, evenly spaced 85 / 88%, CPU 535 / 518 ms. Still costs more CPU than it gives; off.
- **Buffer objects and taken buffers** (count in a diagnostics build, ob1): 16.9 MB a frame of objects, 91% as the upload before; 8.0 MB of taken buffers, 95%. About 30 buffers of 0.5 to 2.5 MB, closed every other frame.
  - `LARP_OBJECT_CHANGED=1` (02b129b3, `shadow/changed.rs`): a copy closed often keeps what it last sent and sends the runs that differ: 15.7 MB compared, 0.58 MB sent in 24 copies; 33 MB kept in RAM. Whole copy queue about 68 -> 24 MB a frame.
  - Taken buffers stay whole: the card writes those too, so what was last sent does not say what the card holds.
  - Pictures of a drive (stills and bursts of 4): complete, steady.
- **larp-134-v7up.exe 7D424ACF** (19faee25, PGO, fat LTO, 14m19s, 0 WHEA): has the heap cuts, not the buffer one. pdb `victory-cache\xperf\pdb-v7up-7D424ACF`.

## 2026-12-24 13:40 to 14:45: marks instead of copies; all upload cuts measured together

- **Buffer cut, with copies kept (co1, 4K):** 30.5 / 30.5 fps against 30.4 / 30.3; below 30: 33 / 34% against 34 / 36%; CPU 509 / 504 against 498 / 513 ms. Small alone. With early copies: 37 / 39% below 30, 509 / 531 ms: still no.
- **Finding what changed, off the game** (9.4 MB, 10% of blocks changed, cold caches): old copy beside, through 4 KB 1.48 ms; AVX2 straight 1.24; **64-bit marks per 256 bytes by AES rounds 0.80**; by 32x32 multiplies 0.86; a plain copy of the bytes 1.11. Marks need no second copy of the bytes (33 MB for the buffers, the heap's range besides). No repeats among 37,426 one- and two-bit changes and 127,937 near-zero blocks.
  In the source from 349a2652: `safecopy::marks_known` (behind the same fault handler as the copies), used by `heapfeed/unchanged.rs` and `shadow/changed.rs`. 111 unit tests pass.
- **All three cuts on against all off (mk1, quick build v7eh, no ERROR in 12 logs):**

| | fps | below 30 | CPU ms a frame | CPU W / load / busiest | copy wait, ms |
|---|---|---|---|---|---|
| 720p, off (3) | 37.6 / 37.8 / 37.9 | 11.6 / 10.2 / 9.7% | 492 / 488 / 486 | 157 / 56% / 71% | |
| 720p, on (3) | 38.9 / 38.6 / 38.9 | 7.2 / 8.3 / 6.9% | 484 / 489 / 478 | 158 / 57% / 72% | |
| 4K, off (2) | 30.0 / 30.0 | 42 / 44% | 497 / 494 | 151 / 45% / 56% | 1.51 / 1.71 |
| 4K, on (3) | 30.5 / 30.4 / 30.3 | 32 / 35 / 37% | 492 / 487 / 500 | 152 / 45% / 56% | 0.93 / 1.01 / 0.91 |

  Pictures of a drive (stills and bursts of 5): complete, steady. **On by default from 23e8c1bb** (`LARP_OBJECT_CHANGED=0`, `LARP_HEAP_UNCHANGED=0`, `LARP_TRANSIENT_USED=0` go back).
- **larp-134-v7ma.exe 28D4A649** (23e8c1bb, PGO, fat LTO, 12m18s, 0 WHEA), archived in `@WORK@/old`, pdb `victory-cache\xperf\pdb-v7ma-28D4A649`.
- **Unzip without the checksum:** 4% less unzip time on 542 streams (180.5 against 187.7 ms), about 0.1% of a frame's CPU. Not taken: the checksum is what tells an incomplete read, which is then read again. Patch `@WORK@/old\unzip-no-checksum-20261224.patch`. Do not repeat.
- **The game's hottest single instructions** (4d9efd0, 4b40, 1d7580, 47dc0) all wait for memory; none is slow arithmetic.
- **The taken buffers (8 MB a frame, 95% the same) must be sent again:** shaders rewrite them in place, the upload resets them. Idea open: a clean twin in card memory, changes sent to it, reset by a copy inside the card.

## 2026-12-24 14:45 to 16:00: new build measured, SSD store again, card-side resets, what frame generation costs

- **larp-134-v7ma.exe 28D4A649 against the play build ADACA1F2 (ns1, 720p, three drives each):** 40.2 / 40.5 / 40.4 against 39.1 / 39.3 / 38.9 fps; below 30: 3.3 / 3.6 / 2.9 against 3.7 / 4.7 / 4.1%; CPU 450 / 443 / 442 against 451 / 450 / 455 ms, 158 / 158 W, load 54-57 / 54%, busiest 73 / 73%. Daylight drive (dy1): 41.7 fps, 2.6%, 427 ms, 161 W, 54%, 74%, no ERROR; pictures by day and (quick build) by night complete and steady. NOT yet the play default.
- **Unzipped data kept on the SSD (`LARP_DSTORAGE_STORE_ZLIB=1`, 20 GB, no rotation), three drives after the one that filled it:** 40.2 / 40.1 / 40.4 fps (the same), CPU **428 / 432 / 419 against 445 ms (-4%)**, 156 against 158 W, load 52-54%, busiest 73%. Corrects the two "no gain" notes above: it saves CPU, not frames. The store takes 15 GB. Same route each time: a first visit gains nothing. Single long frames (50-135 ms) come in every setting, each with another cause.
- **Clean twin for buffers the card writes (`LARP_TAKEN_TWIN=1`, ad6c8ea4, off):** 7.8 MB a frame reset by the card instead of sent. tw1, 4K: 30.5 / 30.6 / 30.2 against 30.3 / 30.3 / 30.4 fps, CPU 487 / 494 / 502 against 511 / 503 / 491 ms. Within the noise alone.
- **Two lighting shaders with fewer registers** (48e74d16cbfa45e3, 1cd9bc634417a981 = AggressiveSinkRemat; nt1, 4K): card 30.09 / 30.21 / 30.27 against 30.37 / 30.32 / 30.36 ms; fps the same alone.
- **The three together (st1, 4K, three each):** 30.6 / 30.6 / 30.6 against 30.1 / 30.4 / 30.2 fps; below 30: 33 / 32 / 31 against 39 / 35 / 37%; CPU 467 / 484 / 489 against 501 / 496 / 498 ms; 149 / 150 / 150 against 152 / 152 / 152 W, load 44-46 / 46%, busiest 54-57 / 56%; card 30.26 / 30.05 / 29.99 against 30.42 / 30.34 / 30.51 ms. **To put on by default in the next build** once the two lighting shaders have had their picture check.
- **Frame generation costs 4.0 ms of card time a real frame at 4K** (nt1: 26.24 / 26.44 against 30.35 ms; 34.4 / 34.0 against 30.3-30.6 fps; CPU 451 / 464 against 450-467 ms, 153 / 154 against 148 W).
- **XeFG told that the picture stays valid (`LARP_XEFG_KEEP_PICTURE=1`, off):** the present's copy 0.91 -> 0.78 ms, but worse overall in all three pairs: 30.1 / 30.1 / 30.1 against 30.5 / 30.3 / 30.5 fps, card 30.44 / 30.58 / 30.68 against 30.40 / 30.23 / 30.11 ms. Probably the copy or a slower read moved to its own queue, which runs beside the next frame and is not in the item list. Not tried: depth and motion vectors the same way.
- **Read, not taken over: fablinoo/kelvaroq (GPL-3.0).** Its memory work is mostly for cards short of VRAM. One idea for here: "direct reads", `OpenExistingHeapFromAddress1` over the title's own memory, so that the card reads rarely read buffers in place with no copy. Other repositories of that name are reported as malware: do not download.

## 2026-12-24 16:10 to 17:45: stacked build, frame generation taken apart, fixed CPU clock

- **Play build is `larp-134-v7ma.exe` 28D4A649 since 16:09** (user's yes; `manual.ps1` before: `@WORK@/old\manual-before-v7ma-20261224.ps1`).
- **`larp-134-v7st.exe` 71C423FC** (8c7b6eb0, PGO fat LTO, 0 WHEA; archived): twins and the two lighting profiles on by default. Pictures by day clean; night still to look at. Its shader settings list changed, so the first start translates the shaders once (2 min).
- **DRIVES RUN AT A FIXED 2.30 GHz FROM 17:22 ON** (`ab_interleave.ps1` turns turbo off and back on; `-Turbo` for the old way). Not comparable with earlier ones. The owner's idea, to take the CPU power limit out. Windows ignores a 2.6 GHz limit on this Xeon. **If a batch is cut off, turn turbo on again** (`PERFBOOSTMODE` 2; `manual.ps1` does it too).
- **What the clock is worth at 4K:** heavy part 30.7 -> 29.2 fps, frames over 50 ms 3 -> 20 a drive, CPU 147 -> 99 W, load 42 -> 54%, busiest thread 56 -> 68%, card waiting for unsent work 0.1 -> 1.5 ms. No thread is full: a chain of short jobs over several threads sets the pace. Full route at 2.3: 31.0 fps, 99 W.
- **Frame generation's 4 ms at 4K (fg1, turbo; base sb4: 30.8 / 30.7 / 30.6 fps, card 30.16 / 30.20 / 30.38, CPU 431 / 443 / 461 ms, 147 / 146 / 149 W, load 43%, busiest 56%):**
  - XeFG reads our depth and vectors without its own copy (`LARP_XEFG_KEEP_INPUTS=1`): 30.7 / 30.9 / 30.7, card 30.12 / 30.02 / 30.19. Small, in the noise; off.
  - Interface not kept apart (`LARP_XEFG_WHOLE_PICTURE=1`): 30.9 / 30.9 / 30.8, card 29.88 / 29.97 / 30.10. A real 0.27 ms, but the interface moves with the picture: measuring only.
  - Its queue at normal priority: 30.6 / 30.6, card 30.25 / 30.12. Nothing.
  - Depth and vectors are at the render size already. What is left is the generator itself.
- **Holding graphics on the CPU for the copies (`LARP_COPY_WAIT_SPIN_US=1000`, qk1, 2.3 GHz):** copy wait 1.3 -> 0.3 ms, but "sent, not begun" 0.3 -> 1.1: 29.1 / 29.4 / 29.1 against 29.1 / 29.3 fps. Moved, not removed. Off.
- **Snapshot slabs** were cleared whole (26 x 256 KiB a frame) for slots that fill a fifth: now only what is used (9a1adbcf, on, too small to measure).
- **Depth twins, 0.8 ms a frame (`LARP_TWIN_LOG=1` with card times):** a 3840x2160 depth texture twin -> depth once a frame; the 1920x1088 stencil plane three times (twin -> depth, depth -> twin, twin -> depth; the middle one looks avoidable: only dispatches in between, and `TwinSync` skips textures with a depth plane); shadow maps 2048, 1024, 512 x 3.
- **Card time that is the layer's own, st4:** ray-tracing builds 1.90, FSR 1.60, waits for the copy queue 1.15, between lists of one submission 1.00, depth twins 0.82, list starts 0.57, mip copies 0.30, present's copy 0.24 (`victory-cache\scripts\layercost.py <label>`).
- **Console:** no public timing by pass. With its cap off by a bug a Series X averaged about 36 fps at 1440p internal.
- **A drive froze while loading (fg1-5, 16:38):** every thread suspended, 0% CPU, no error; the bench ended it after 15 min. Not a lock of ours as far as the stacks show; cause unknown. Dump: `victory-cache\dumps\hang-v7st-20261224-1638.dmp`.

## 2026-12-24 17:45 to 18:20: rdna3-tester pack done, night pictures, stencil skip

- **`to-team\vodka-v7-rdna3-tester-20261224.zip`**, 237,343,283 bytes, SHA-256 C5E0F7843D9A087E7FEFFC96432D26FCE512FDFC0F7BF7BBAD3F423566C68283. Exe `larp-134-pgo.exe` = v7st 71C423FC. 2321 files, each read back identical. No cache, no save. Source, 74 patches, PGO profile, docs, CSV and 508 raw runs inside.
- Tried here from its own folder: cold start 3 min, drive 39.2 fps (720p internal, turbo on, CPU 150 W, load 57%, busiest 73%), one `improve.py` round, `play.ps1` to the menu with an empty data folder. Not tried on the 8700G / RX 7800 XT.
- Two faults found by that and fixed: the administrator check stopped `ab_interleave.ps1` at once; `improve.py` did not fill a disk cache before judging it. The second fix was only checked by starting the script, not by a round.
- **v7st pictures by night clean** (sp3, `reports\shots-1224\st-night3`), by day clean (sp2). Looked at by eye, no matched reference frame.
- **Stencil skip (`LARP_STENCIL_SAME`, v7el, sl1, 2.3 GHz, 4K):** on 29.5 / 29.3 / 29.4 fps, off 29.5 / 29.3 / 29.3; under 30 fps 45.0 / 47.3 / 46.1% against 45.2 / 47.2 / 46.8%; over 50 ms 17 / 13 / 12 against 15 / 18 / 26; CPU 593 against 597 ms, 99 W, load 54%, busiest 67 / 68%; card 30.09 / 30.28 / 30.20 against 30.11 / 30.15 / 30.05. **No gain shown**: the judge's "better" rests on one drive with 26. The per-copy timing looks the same both ways too, so whether the copy is cut is unproven. Off by default.
- One drive (qk1-6) failed: the bench could not make its script camera. Left out.

## 2026-12-24 18:20 to 20:20: why no thread reaches 100% (v7st, 720p, 2.30 GHz; the owner's goal)

- **Answer so far:** a frame of ~28 ms is one chain of ~29 ms of real work with ~2 ms of waiting (trace th1), and the chain changes thread ~95 times a frame. ~20 ms of it is the title's own simulation jobs on its 8 workers. So one thread's worth IS full, but no single thread holds it. The chain is flat: the largest named job is title function 4f2b980, 0.9 ms a frame.
- **The frame has two halves** (`timeline_frame.py`): ~12 ms where 8 recorders, 8 translators and the workers want ~27 threads, then ~13 ms where recorders stop and translators run dry (~6 ms idle). Workers at work, ms a frame: none or one or two 7.3, all eight 13.8.
- The thread with 71% and priority 24 is the title's SOUND mixer, not its main thread. The main thread (title-main) runs 1.3 ms a frame.
- **Ruled out, each with drives (base 36.0 to 36.5 fps, 2.85 J a frame):**
  - Core placement (`bin\place_workers.py`, CPU sets): 8 workers a core each 34.6 / 34.9; also the 5 recorders 34.9 / 34.8; translators away from the workers 35.2 / 36.1; all kept strictly apart 31.4 / 32.6; recorders on cores 1-5 and the rest elsewhere 34.8 / 34.4; softer form 36.3 against 36.4 over 4 pairs; workers off core 0 36.4. `LARP_CORES=title` 35.5 against 36.5. (Batch tw2's twb / twc applied nothing: a bug in the helper.) Sharing a core costs these threads little: they mostly wait for memory.
  - More job workers (jf1, 12/23): 12 or 16 instead of 8: -1 to -3% fps, +5 to +12% CPU.
  - The card: 480p gives 36.4 fps, 720p 35.6.
  - Sleep states: a woken thread runs after 7 us (p50), 18 us (p99).
  - Uncore clock: this chip lowers it when cores compute without touching memory (L3 22 -> 40 ns, RAM 107 -> 156 ns, `tools\corelat\memlat.exe`), but not in the game (L3 23, RAM 112-125 ns during a drive, `memprobe.exe`).
- **Topology:** ring 1 has 8 cores and the PCIe link, ring 2 has 10 cores (Molka et al., ICPP 2015). Core-to-core 70-140 ns, cores 11-17 about 10% slower. Driver interrupts: ~10% of processor 1.
- **Open:** BIOS option Early Snoop (off costs ~12% RAM delay in that paper; ours is 107 ns); async compute beside 8 recorders (the title has 12 command contexts; 8 recorders with async for all need 17); `mips::residency_update` holds the render thread ~3.2 ms in the ~13% of frames where the simulation waits for it.
- New tools (victory-cache\scripts): `thread_states.py`, `thread_waits.py`, `narrow_phases.py`, `timeline_frame.py`, `gate.py`, `thread_incl.py`, `chain_jobs.py`.

- **Retests at the fixed clock (tt1, 3 drives each, base 36.5 without its locked drive):** 6 translators 35.7 (busiest thread 79%, but slower); `LARP_JOIN_WAKE=1` 36.4; `LARP_THIN_SPIN_US=0` 34.7 / 35.8 / 37.0. Nothing kept.
- **No frame cap in normal drives (tf1, 2 each, base 36.0 / 36.9):** `LARP_FRAME_PACING=0` 37.0 / 36.4; `LARP_FRAME_RATE=120` 36.4 / 36.3; both 36.8 / 36.4. The adaptive pacer is not in charge while XeSS generates.
- **RARE FAULT, cause unknown: a drive locks at 28.9 fps.** tt1-9-tb0 (`20261224T231146Z-73b4b962`): normal for its first seconds, then ~34.6 ms a frame to the end, CPU load 50%, card 66%. 1 of 560 drives. Same exe and settings as its neighbours. Leave such a drive out: it turned three verdicts of the judge the wrong way.
- **The judge (`improve.py`) calls differences inside the spread "kept" or "worse".** At 2.3 GHz, 720p, the base spreads 35.7 to 36.9 fps. Do not trust under 3 drives each or under ~0.7 fps.
- **What is left for a fuller thread:** the title's own simulation chain. Its largest named job (4f2b980, by its look the physics solver) is 0.9 ms of ~28. No single patch found that would do it.

### 20:40 to 21:05: two more suspects measured (720p, 2.3 GHz, v7st)

- **Our compare reads pushing the game's data out of the shared cache: small.** Drives xd1, 3 each, a helper beside the game (`bin\dose_reads.py` + `victory-cache\tools\corelat\dose.exe`): base 36.8 / 36.7 / 36.7 fps, 504 CPU ms; helper burning CPU only 35.8 / 36.5 / 35.9, 518 ms; helper reading 90 MB a frame 35.2 / 35.4 / 35.6, 531 ms. So 90 MB of reads cost ~0.7 fps beyond their CPU time. Ours are ~45 MB a frame: at most ~1% to win. The off-game test (`pollute.exe`) did not repeat; do not quote it. `prefetchnta` did not help there.
- **Hand-overs between threads: small.** New `handovers.py` on trace th1: 95 a frame, 0.64 ms of start delay a frame in all; worker-to-worker ones where the waker stops at once: 6.5 a frame, 0.04 ms. Running the next job on the same worker can win ~2% at the very most.
- **Render thread, our own code (sampled time, ms a frame, includes title code called back):** enqueueing_lists 3.30, mips::residency_update 1.76, dirty thunk 0.84, tex_unlocking 0.41. This thread gates only ~13% of frames.
- **Conclusion:** no blocker found that a patch could remove. The chain is work, not waiting. A single thread at 100% would need the title's job graph moved onto one thread, and that can win ~2% at most.

### 21:00 to 21:25: texture releases moved off the render thread (`LARP_MIPS_LATER=1`): no change in fps

- Trace th1: in 104 of 594 frames the pool threads stand still 3 ms or more, and in the starts looked at they wait for `mips::residency_update` on the render thread. Its cost is spread over ~45 functions.
- New `crates/larp-gpu/src/later.rs`: handle releases and freed view slots go to thread `larp-mips-later`. Off by default, NOT committed (vodka077v5 working tree). 181 focused tests pass. Quick exe v7lt 5023891A.
- Drives lt1, 5 each, 720p, 2.3 GHz: off 34.7 fps, 563 CPU ms, 104 W, busiest thread 74%; on 34.7 fps, 565 ms, 105 W, 74%. Over 50 ms 2.6 -> 1.6 a drive, inside the spread. Pictures not checked.
- Quick exes (no fat LTO, no PGO) run ~2 fps under v7st: compare them only with themselves.
- Stopped here at the owner's request (they play now).

### 21:40 to 22:00: why a "busy" thread still does little (no build, no drive)

- **Read together with the 12/23 counters (V7g): game threads finish 0.64 instructions per cycle with 6.0 last-level misses per 1,000.** At 2.3 GHz a RAM read of ~110 ns is ~250 cycles, so 6.0 misses are up to ~1.5 of the ~1.56 cycles an instruction takes. Upper limit: waits overlap. So the wall is most likely RAM delay, not scheduling. 2 MB pages gave ~1%; the misses are flat over the title's code.
- CPU runs with no microcode update (registry: Update Revision 0). One NUMA node, so Cluster on Die is off or not in effect. 4 x 16 GB DDR4-2133, one per channel.
- LibreHardwareMonitor's driver (PawnIO) answers only a few registers; it returned 0 for prefetchers, uncore ratio and C-states: "not allowed", NOT their value.
- **Early Snoop:** the published 12% is from a TWO-socket system. No figure found for one socket: the gain here may be smaller or nothing. No source found for the X99-T8's menus.
- `manual.ps1` starts v7st by default now.

## 2026-12-25: state for whoever continues (details in RUN_LOG.md, 12/24 22:00 on)
- **The stack:** `LARP_CARRIERS=1; LARP_LARGE_HEAP_MB=6144; LARP_INFLATE_CACHE_MB=2048` (with the SSD store on) plus the trims now on by default in `2fdb23e9`. Quick exe: 35.6 fps / 540 CPU ms against 34.5 / 563 (4 drives each). Full build v7su to be tested against v7st 71C423FC.
- **Judge by trace, not totals:** `victory-cache\scripts\traced_ab.ps1` (profile by setting), `trace_drives.ps1` + `blocked_by.py` (where our threads sleep) + `chain_where.py` (whose code is on the chain that sets the frame time). First check that the switch changed its own function at all: mp1 compared a build with itself.
- **Closed, with the cause known:** objects in mapped card memory (stutter fixed, but whole copies cost more than comparing), help from the submit thread (that wait is not on the chain), 7 / 6 / 10 translators, `LIST_SPLIT=24`, `HEAP_SCATTER`, `PRELUDE_UPLOADS`, `CARD_PRELUDE`, `JOIN_WAKE`, `THIN_SPIN_US=0`, `MIPS_LATER`.
- **Open:** views fetched ahead (removed, to rebuild), `HEAP_DIRECT` at 4K (may help the card; +18 ms in ntdll from a lock at 720p), copies in `dstorage` (~3 ms), HostList recycling (~3 ms).

## 2026-12-26 03:46 local: how to test now (read this first; replaces older advice where they differ)

- **First off the game, then one traced drive, then one sweep a batch.** A drive cannot show 1-2 ms of a function: two drives of the same exe differ by more. The bench below shows ~10 ns a table.
- **Bench of a draw's table lists, no game needed:** `victory-cache\scripts\bindbench.sh` (V7 source folder `vodka077v5`, commit 951d7f25, test `draw::tests::what_a_tables_list_costs`). It runs the real `State::stand` on the real card with 4,000 tables of 9 entries (4 plain buffers, 4 textures, 1 constants) and prints ns a table and a checksum of all words. **The checksum must stay the same (543cba5b06a6e10d) or the change is wrong.** About 1 s a run once built.
  - The tables are MADE UP in the proportions counted in a drive. They are not recorded from one yet: textures are views of nothing, so residency and uploads are not in it. A gain here still needs a traced drive.
  - First version: all data in this core's cache. The game's tables come from another core: see RUN_LOG for the version with that.
- **Result that taught this:** skipping the fetch hints of the ~40,000 plain-buffer entries a frame: 894 -> 916 ns a table (4 runs each, same words). A hint does not wait, so it costs next to nothing; finding out which ones to skip costs more. The work per entry is what must go, not the hints.
- **Never compare a quick build with a full one.** Quick builds overstate: `State::bind` 141 ms quick, 107 ms in the full build. fps likewise.
- **Never wait for a drive by time:** `victory-cache\scripts\watch_drive.sh` returns when the game ends or a failure line appears.
- `improve_here.py --read` leaves crashed drives out without a word: look at `exit=` in the batch output.
- `ab_interleave.ps1` shows the performance counters by default (`-NoOverlay` hides them) and does NOT protect the save: copy it first, compare after.
- Unbuffered reads of a file that has data in the Windows file cache are done one at a time: read the SSD store all direct or not at all.
- More tools (victory-cache\scripts): `trace_drives.ps1` (traced drive), `two.py` (two traces side by side), `tree.py` (what is under a function), `src_lines.py` / `cold_loads.py` (hot lines, first reads; need the exe beside its pdb), `ram_drives.py <tag>` (RAM of the whole PC in a drive).

### RAM

- Whole PC, median / most, fast-drive-short: 12/24-25 (tm1, unzip cache 12 GB) 34 / 38.1 GB; same day with `LARP_INFLATE_CACHE_MB=2048` and the SSD store 29.7 / 30.0; now (vas, v7va, 12/26) 32.8 / 33.2 GB. The PC had 21 GB in use at the first sample now and 13 GB then, so the game itself takes clearly less than the 5 GB of the peaks show; how much exactly was not measured.
- Cause: the unzip cache at 2 GB in place of 12, and the unpacked data on the SSD. Reserved (committed) memory did not fall: ~50 GB then and now.
- Fewer Windows page-moving bursts was seen with it (0 in 3 drives against 2 in 3), few drives.

### 2026-12-26 04:11: what a round of the loop costs, and rules for it

| Step | Time now | Note |
|---|---|---|
| Bench off the game: build + run | 60 s | 57 of it compiling the test program with all 2,900 tests; our library alone is 21 s. To do: a bench program of its own |
| Drive, start to end | 95 s | a traced idea needs one drive |
| Unpack a trace | 36 s | was over 2 minutes; all cores, in memory, only the pack is written |
| Compare two traces (`two.py`) | 18 s | one core; run it beside `tree.py` (4 s) and `src_lines.py` (19 s) |

- **Never drive the "before" again when its trace exists** (same exe, same settings). Reuse vat-1-va0 / vq-1-va0 for v7va.
- Do not write dumped trace text to disk (4.4 GB a trace): pipe it.
- `improve_here.py` now lies in `victory-cache\scripts\judge`.

### 2026-12-26 04:34: faster loop, and one drive for up to eight switches

- **Bench: `scripts\bindpair.sh`** (committed code against the working tree, turn by turn, same words checked). Build after a change ~23-33 s, a run 1-2 s.
- **`scripts\report.sh <old pack> <fps> <new pack> <fps> <function> <exe by its pdb>`**: all trace reports at once, 21 s.
- **One drive, several switches:** `LARP_AB=LARP_X+LARP_Y,0.5` in the drive's settings (example: `qb` in ab_interleave.ps1), then `ab.py <pack> <benchmarks\run\victory.log> [regex=name ...]`. Error about +-0.7 to 1 ms a frame for one function, +-9 for the total. Put the switch that matters most FIRST (it turns fastest). Only switches made with `abtest::Switch` or `perf_flags::env_bool`, and only those that may change between two uses.
- It does not replace the sweep: the verdict on fps and lows still comes from whole drives of the full build.

### 2026-12-26 07:00: guarded steps, what the game reads, what single drives cannot tell

- **Every step runs under a guard:** `py -3.11 scripts\guard.py <seconds> <command>` stops it with a reason. No waiting loops by hand. `scripts\try.sh <setting> <tag> [track]` = build + tests + drive + reports; `drive.sh <settings> <tag> [track]` = drives only.
- `dev.sh check` now covers the whole program (it missed `apps/larp` before), `dev.sh app [filter]` runs that part's tests.
- **What the game reads:** setting `rl0` (`LARP_READ_LOG=<file>`), then `reads.py <file> <skip s>` (bytes, how much again), `lives.py` (how long memory is held, pool and budgets), `loop_blocks.py` (names of what is in the blocks). `rk1` = the same with the grace period on.
- **CPU under any set of functions:** `incl.py <pack> <fps> "name=rva-rva" "name=~regex"` (a `~`, not slashes: Git Bash turns `=/x/` into a path). Windows' own share: `kernel_time.py <pack> <fps>`.
- New track `fast-drive-short-actor`: the player moves along with the camera.
- **A trace covers 16 s** (second 60 to 76). Two single drives of the same exe differ by up to +-10 ms of CPU a frame: judge a change under 2% only by the functions it touches, then by the sweep.
- Try a hook on something the title does for many kinds of objects on one kind first: all at once stopped the game.

## Tools added 12/26 (morning)
- `zone_diff.py <logA> <logB> [~regex]`: card time per kind of work, two drives with `LARP_CARD_TIMES=1`. `cardsum.py <tag>`: totals and gaps.
- `gpu_drive.ps1` + `gpu_gaps.py`: the card's own queue. `rt_builds.py`, `rt_calls.py`, `rt_twins.py`, `rt_why.py`: ray-tracing builds from a drive with setting `lbm`.
- `pics.ps1 -Set <s> -Tag <t>`: stills and motion bursts on two tracks. **Takes ~330 s: `guard.py 340`.**
- `guard.py` puts the installed exe and turbo back when it stops a drive. Settings `rb0`/`rb1` (one build off/on), `qm1` (joined submissions), all with card times.

### Tools of 12/26 morning (card queue and CPU threads in one recording)

- `trace_drives.ps1` now also writes `<name>-dxg.gz` (the card's queue packets) beside the pkl; `dxg_dump.py <etl> <out>` does it alone.
- `gpu_maps.py <dxg.gz>`: gaps of the main queue by how many remap waits they hold. `gpu_holes.py <dxg.gz> <pkl> [rows] [min ms]`: the longest gaps, and what the CPU threads and other queues did in them.
- `hole_blame.py <dxg.gz> <pkl> [min ms] [thread] [rows]`: what the sending thread did in all gaps where the work came late.
- `thread_in.py <dxg.gz> <pkl> <thread text> <regex>...`: running and sleeping time of one thread inside chosen functions, over the whole recording.
- `wait_step.py <text of the guard command>`: sleeps until a guarded step ends. `drive.sh` takes several settings with commas (`ta1,li0,ta1`): pass them to `drive.sh`, not to `powershell -Command`, which splits them.
- `pics.ps1` runs two routes: guard limit 345 s.
- `list_late.py <dxg.gz> <pkl>`: who ends the sending thread's waits for lists, and what that thread did meanwhile. `list_cost.py <dxg.gz> <pkl> [rows] [thread] [under]`: CPU of the list workers by function, with the driver's part.

## 12/26 12:50: direct drawing (`dd1`)
- `ab_interleave.ps1 -Order dd1 -Track fast-drive-short [-Trace]`, exe `larp-134-v7df.exe`, pack `v7e.pack`. After a new pack: `bin\direct_prepare.ps1 -Exe <exe>` first (about 10 min, no game window; only programs that changed).
- `LARP_D3D12_DRED=0` used to turn crash recording ON in direct mode (up to 569ca730). Speeds of ddB to ddE do not count.
- Switches: `LARP_PC_ROWS_ALL=1` (all plain textures back to the processor), `LARP_LARGE_TITLE_HEAPS=0`, `LARP_HEAP_UNCHANGED=0`, `LARP_PC_RENDER_TIMES=1` (card times by kind, costs a little).

## 2026-12-26 14:05

The loop and all commands in one place: `HANDOFF-START-HERE.md`, sections 4 and 5. New tool: `card_compare.py` (card time per shader, play build beside direct drawing; laps `-Order tac,ddc`).
