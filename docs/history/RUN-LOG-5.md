## 2026-12-26 ~14:47-15:45 local: mapping wait chain (2.2a) on direct drawing, first pre-back experiment, guard/cache notes

### State and constraints
- Source: `@WORK@\runners\vodka092`, branch `v7/092`, base `9600c88c`; changes below are uncommitted working-tree edits in `crates/hustler-pc/src/render/space.rs`, `render/mod.rs`, `render/hooks.rs`, `system/streamed.rs`.
- Installed play build untouched (`bin\larp-134-v7tq.exe` 431A8C51; `bin\larp-134-v6.exe` restored 121B4579 after every sweep); live backup before this session `@WORK@/old\live-7952987A-before-20261226-1450` (live compared equal after failed runs).
- PresentMon (`pm-*.csv`) did not start in this session's `ab_interleave.ps1` runs (`NO PRESENTMON DATA`); numbers below use Virage `presents.csv` (DXGI present pairs -> real frames), `cpu-*.csv` game CPU counters over flight, and OHM rows inside the flight window. Same parser used for older `ddO`/`ddN` runs for comparison; `playmed.py`/`lows_all.py` PresentMon numbers may differ slightly.
- `guard.py`: the 10 s log-silence rule kept killing direct starts during the 101,190-pipeline preparation, whose progress lines print every 10.04 s. `guard.py` was changed to 25 s silence (backup `@WORK@/old\guard-before-20261226-1527.py`). Also `ab_interleave.ps1` got new settings `dd256`, `dd128`, `ddback`, `ddbase`, `ddbpin` (appended lines only); `larp-134-v7dq.exe` was overwritten with new quick builds 259AACFE, 7E90FD4E, 28DD5B4D; symbols saved under `victory-cache\xperf\pdb-v7dq-<hash>`.

### 256 MiB heap experiment (negative / not a lap)
- `dd256` (`LARP_PC_RENDER_HEAP_MIB=256`) first start `20261226T175444Z-e318307d` and second `20261226T175645Z-0717f34c` did not reach flight: first stopped during startup pipeline loading, second during direct pipeline preparation. No speed measured. The aborted starts triggered the direct renderer's driver-cache look-again (101,190 pipelines), which was slow and fragile until the cache was rebuilt. Do not retry giant render heaps before fixing the pipeline-cache startup path.

### Mapping experiment code
- `Space::back_for_good(address,len)` maps streamed chunks ahead and pins granules (`Part::pinned`, `held += 1` so buffers leaving do not hand tiles back). `Space::want_back(address,len,pin)` queues 16 MiB pieces to the `Space::work` worker (`Backing::wanted`), so heap creation/mapping never runs on the file-loading thread; worker calls `back_locked` and optional `pin_locked`.
- `system::streamed::Pool::hand_out` calls `render::memory_comes(at, bytes)` only for `Side::Card` chunks. Switches: `LARP_PC_BACK_STREAMED=1` (enable), `LARP_PC_BACK_STREAMED_PIN=1` (pin for good; otherwise ordinary `back` and buffers release tiles normally 6 frames after last use).
- Test added `render::space::tests::memory_backed_for_good_stays_and_serves_later_buffers` (passes); `dev.sh check` passes.

### Measured runs (fast-drive-short, 720p internal / 1440p output, 2.30 GHz, turbo off, tracked; labels as in logs)
| run | build / config | real fps | 1% low | 0.1% low | p50/p95/p99 ms | max ms / >50 ms | CPU ms/frame | CPU W | GPU W | own heaps max MiB / at once |
|---|---|---:|---:|---:|---|---:|---:|---:|---:|---|
| `20261226T173427Z-9e957cad` `ddN-2-dd1` | old quick 01D243E5, control, untraced | 36.43 | 21.90 | 17.02 | 26.63/33.84/39.74 | 58.8 / 4 | 394.6 | 96.7 | 122.5 | 2948 / 9 |
| `20261226T183722Z-49528f01` `dde-2-ddbase` | new quick 7E90FD4E, control, untraced | 36.19 | 19.68 | 11.77 | 26.92/33.25/40.57 | 85.0 / 5 | 396.0 | 95.7 | 121.5 | 2948 / 9 |
| `20261226T183543Z-91c97ef1` `dde-1-ddback` | 7E90FD4E, sync pre-back no pin, Card only, untraced | 35.90 | 17.63 | 4.74 (one 211 ms frame) | 27.07/33.47/39.70 | 211.0 / 4 | 391.6 | 95.4 | 124.0 | 3460 / 11 |
| `20261226T184114Z-95ad2bb1` `ddg-1-ddback` | 28DD5B4D, async pre-back no pin, Card only, untraced | 35.86 | 21.04 | 10.80 | 27.18/33.66/39.46 | 92.6 / 4 | 404.0 | 95.9 | 119.0 | 3460 / 9 |
| `20261226T184252Z-ebf24f4f` `ddg-2-ddbpin` | 28DD5B4D, async pre-back + pin, Card only, untraced | 35.70 | 19.94 | 13.09 | 27.10/34.28/40.70 | 76.4 / 6 | 397.1 | 96.7 | 117.0 | 4292 / 9 |
| `20261226T184429Z-ce8fd7be` `ddg-3-ddbase` | 28DD5B4D control, untraced, **contaminated** (exit 3) | 35.83 | 20.27 | 12.00 | 27.06/34.14/41.15 | 83.4 / 4 | 401.1 | 96.0 | 120.0 | 2980 / 9 |
- `cpu_drive` / OHM flight window values; GPU 3D load in ddg runs 91.6 / 93.5 / 93.0 %. No untraced config shows a real fps or 0.1%-low gain over control; all have 4-6 frames over 50 ms in the measured flight.

### Traced comparison for the wait chain (ddO before vs ddb first pinned version)
- `ddO-1-dd1`: `20261226T173804Z-84c2e908` (old quick 01D243E5), traced: 34.34 fps, 18.69 / 14.24, CPU 417.1 ms, 116.5 W GPU. Main graphics queue (`f2a9cdd0`, fence `c85c9310`): mapping-fence holes over 0.3 ms **33 one-wait (0.31 ms/frame) + 5 two/three-wait (0.02 ms/frame)**; paging jobs 8.3/frame, 254 in holes; mapping calls 11,197, rows 39,328.
- `ddb-1-ddback`: `20261226T182617Z-0f6306ad` (quick 259AACFE, first sync pre-back + pin, all chunks), traced `xperf\ddb-1-ddback.pkl`/`-dxg.gz`: 34.05 fps, 18.72 / 8.34 (one 119.9 ms frame during trace), CPU 419.2 ms, 120 W GPU. Main queue: mapping-fence holes **7 one-wait (0.07 ms/frame) + 2 two/three-wait (0.02 ms/frame)**, longest mapping-fence wait 8.0 -> 5.2 ms; paging jobs 5.0/frame, 87 in holes; mapping calls 5,208, rows 15,625. **The mapping wait chain on the drawing queue was cut about 89% in over-0.3-ms holes and total calls about halved.**
- But no-wait main-queue holes rose 0.81 -> 1.24 ms/frame in that traced pair, and late holes (work >=4 ms late) 468 -> 540, 5005 -> 5798 ms; after making pre-back asynchronous, the synchronous `making memory for that 42.0 ms (3)` stalls disappeared from flight long-frame lines, but the average/0.1%-low numbers still did not improve.

### Long-frame facts (what 0.1% lows are made of)
- Warmup/world-load hitches are not in the flight-only numbers above: every run logs a ~650-670 ms world-load frame (`buffers` ~115-142 ms, `mapping memory` ~111-124 ms, `making memory for that` ~91-112 ms, textures 2 ms) and a ~333-380 ms frame (textures/buffers/mapping memory). These inflate the in-game panel's last-minute 0.1% low / longest 666 ms shown in the owner's screenshot; the panel also shows VRAM **11.2 of 14.2 GB budget** (budget, not usage).
- Flight frames over 45-50 ms in `ddg`/`dde` logs are mostly `making textures` 20-41 ms + `buffers` 10-25 ms, and `asleep until the card was so far` 20-79 ms (e.g. `ddg-base` frame 736 109.4 ms: 79.4 ms asleep for card + 41.2 ms making textures; `ddg-pin` frame 1910: waiting for textures 37.7 ms). `mapping memory` in flight is mostly 0.4-3 ms (one 46.5 ms/503-call burst in `ddb` at 4 s after walk/teleport with synchronous heap creation; async removes that stall from load threads).
- **Conclusion of round:** the mapping-fence chain is genuinely reduced, but it is not what now sets the average or 0.1% low on short flight; the worst frames are texture upload/allocation bursts, buffer work, and card waits, plus load-phase hitches. Keep the code behind switches (default OFF), do not call it a win yet; next inspect texture creation (`files_card`/`Textures`), buffer copy work, and `asleep until the card was so far` in the newest traces, and obtain a fresh GPU trace of the async config before committing.

### Open items / next
1. Restore PresentMon display-time capture (diagnose why `pm-*.csv` stopped) so 0.1% lows match the owner's target definition.
2. Trace the async no-pin config (`LARP_PC_BACK_STREAMED=1`, no pin) to see if mapping holes stay low without the no-wait-hole regression; otherwise drop/rotate the pre-back path.
3. Attack texture/buffer creation and card-wait long frames; focus on 0.1% lows and zero frames >50 ms after drive begins, not average fps.
4. No commit/push yet; source changes uncommitted. No play-build change; installed exe still `121B4579` verification slot, play launcher still `larp-134-v7tq.exe`.


### 2026-12-26 ~15:50 local addendum: async pre-back trace (`ddi-1-ddspan`) and flight-start long-frame evidence
- Run `ddi-1-ddspan` `20261226T185010Z-b9dae316` (quick 28DD5B4D, `LARP_PC_BACK_STREAMED=1;LARP_PC_RENDER_SPANS=1`, traced, complete): **34.63 real fps, 1% 21.14, 0.1% 11.16, p50/p95/p99 28.43/34.76/39.14 ms, max 89.6, >50 ms 1, >100 0**, CPU 413.3 ms/frame, CPU 95.8 W, GPU 113 W, 3D 92.0%. Trace `xperf\ddi-1-ddspan.pkl`/`-dxg.gz` unpacked; raw ETLs deleted. Trace starts 18:51:09 (flight 18:50:51.6-18:51:36.7); flight first 2-3 s included in presents metrics.
- Main queue (`ce224de0`, fence `c85c8310`) waits in holes: over 0.3 ms **0.10 ms/frame one-wait + 0.04 ms/frame two/three-wait = 0.14 ms/frame** (ddO before: 0.31+0.02=0.33; ddb pinned: 0.07+0.02=0.09). No-wait holes **0.51 ms/frame** (ddO 0.81; ddb 1.24); total main-queue holes 0.65 ms/frame (ddO 1.14; ddb 1.33). Main queue waited 477 times, held 26.4 ms in 13 s, 20 times over 0.3 ms, longest 7.8 ms (ddO 491 waits, 37.0 ms, 28 over 0.3, longest 8.0; ddb 240 waits, 8.3 ms, 3 over 0.3, longest 5.2). Paging jobs 6.7/frame, 118 in holes (ddO 8.3/254; ddb 5.0/87). Mapping rows/calls: 22,735/7,121 (control 38,175/11,056). So async no-pin cuts mapping holes ~58% vs ddO and does not regress no-wait holes like pinned did; traced fps +0.29 vs ddO.
- `LARP_PC_RENDER_SPANS=1` long-frame spans from `ddi` log (thread ids are OS thread ids; spans >=300 us kept):
  - Before flight (world load/teleport): frames 122 (655.5 ms: mapping memory 115.7 ms/135, making memory for that 105 ms, buffers 130.7 ms, mapping calls 2), 98 (407 ms), 591 (359 ms). These are the in-game panel's 0.1% low 2 / longest 666 ms picture (panel last minute includes load).
  - Flight start (flight 18:50:51.6): frames 1241 **84.5 ms** at +2.1 s: `[71280] sleeps for the card 39.7 ms` (`Word::wait`), buffers 16.5 ms (2364), making textures 11.9 ms, mapping memory 4.6 ms (501), five 32 MB buffer heaps on `pc-memory` (worker spans 5-9 ms each); frame 1242 **55.5 ms**: `[16636] hands over the picture 39.9 ms` (Present call blocks), making textures 26.7 ms (625), buffers 11.2 ms; frames 1245/1248/1251/1252/1255 45-50 ms at same second with making textures 26-39 ms, buffers 5-24 ms. Frame 1689 49.6 ms at 18:51:06: making textures 28.7 ms (637), buffers 16.7 ms, heap creations 1.1-1.2 ms on `pc-heaps-files`; frame 2345 45.9 ms at 18:51:26: making textures 15.2 ms, buffers 11.3 ms.
  - `late_holes.py` on ddi still shows chains where thread 16636 sleeps, worker 71280 runs 7-9 ms in `views::note`/`textures::hand_out_whole`/`residency_update`, then `vodka::subrender::run_phases` waits for slowest recording worker; top own running costs remain `Recorder::arguments`/`cell`/`table_again`. So both chains exist: card wait/present backpressure and late worker submission.
- **Next concrete diagnostic:** capture a trace at flight start (delay 0) to find what holds thread 71280 in `Word::wait` for 39.7 ms and why Present blocks 39.9 ms in the next frame; the existing trace starts 14 s later and misses that 0.1%-low frame.


### 2026-12-26 ~15:56-16:02 local addendum: flight-start trace (`ddh-1-ddspan`), untraced spans run (`ddf`), commit
- `ddf-1-ddspan` `20261226T185614Z-e42c39fc` (quick 28DD5B4D, `LARP_PC_BACK_STREAMED=1;LARP_PC_RENDER_SPANS=1`, untraced, complete): 35.94 fps, 1% 20.44, 0.1% 8.71, p99 38.89 ms, max 114.8 ms (>100 1), >50 ms 4, CPU 390.6 ms, CPU 95.8 W, GPU 119.5 W, 3D 90.9%, OHM mem 12327 MB.
- `ddh-1-ddspan` `20261226T185800Z-ce729d22` (same config, flight-start trace `xperf\ddh-1-ddspan.pkl`/`-dxg.gz` captured 18:58:44-18:59:18 UTC, raw ETLs deleted): 33.92 fps, 1% 19.84, 0.1% 13.48, p99 44.07 ms, max 74.2 ms, >50 ms 4, CPU 423.7 ms, CPU 95.8? (CPU W 97.3, GPU 102.5 W parsed over flight; GPU 3D 92.5%). Trace overhead lowers fps; main queue holes: 0.38 ms/frame one-wait + 0.02 two/three-wait = 0.40 ms/frame, no-wait 0.58 ms/frame; paging 7.4/frame, 227 in holes; paging kind 119 = 151, 0.39 ms mean. This is flight-start load, so mapping waits are higher than mid-flight `ddi` (0.14 ms/frame) but still below `ddO` load.
- Flight-start spans (`ddh` log): frame 1229 66.3 ms (18:58:43.19) `[20200] sleeps for the card 31.4 ms`, buffers 10.2 ms, mapping 3.8 ms (380), pc-memory 32 MB buffer heaps 3x (10.2, 8.2, 8.3 ms); frame 1230 49.7 ms `hands over picture 31.4 ms` + making textures 76.6 ms. Frames 1662 (53.2 ms), 1877 (64.6 ms), 1881 (57.0 ms), 2114 (45.5 ms) inside trace: making textures 1.8-25.7 ms, buffers 4.1-13.2 ms, mapping 0.3-0.4 ms; `a queue had nothing to do` gaps 7-15 ms. `late_holes.py` ddh: 577 holes >=4 ms late, 6354 ms; top chain thread 30224 sleeps, worker 20200 runs `Space::write`/`Buffers`/`Recorder::arguments`; `run_phases` waits on slowest recorder; `Recorder::arguments` 359.7 ms total in late holes, `table_again` 57.4 ms.
- Conclusion unchanged: mapping-fence chain is cut; the **0.1% lows are set by flight-start texture creation/heap bursts, buffer copies, a title thread waiting 20-40 ms on a card word (`Word::wait`), and Present blocking 30-40 ms in the next frame**, plus late submission behind the slowest recording worker. In-game panel's 0.1% low 2 / longest 666 ms is the pre-flight world-load frames (647-670 ms, 335-407 ms) whose biggest our-side items are mapping memory ~110-124 ms, buffers ~130 ms, making buffer heaps ~91-112 ms.
- Committed local only: `f803add1` "Direct draws: streamed memory gets tile mappings before it is used (opt-in)" on `v7/092` (4 files, +122/-4); default off; not pushed. Installed play build untouched; `larp-134-v6.exe` = 121B4579;


### 2026-12-26 ~16:07-16:12 local: start-stall switches (heap ahead / texture spares / no texture wait) and repository updates
- Quick build `B355BBC7` adds env switches: `LARP_PC_HEAP_AHEAD_MB` (buffer upload heap free reserve; default 64), `LARP_PC_TEXTURE_SPARES=<small>,<large>` (default 8,4), `LARP_PC_TEXTURE_WAIT_MS` (how long a draw/copy waits in `Files::now`/`bring` for a file texture; default 50, 0 = never wait). `dev.sh check`, focused test and build pass.
- Single untraced laps, 1440p out / 720p internal, 2.30 GHz, fast-drive-short, all with `LARP_PC_BACK_STREAMED=1`:
  - `ddj-1-ddah` `20261226T190742Z-e1ff11fb` (heap ahead 512 MiB + texture spares 16,8; **contaminated**): 35.68 fps, 1% 21.01, 0.1% 11.84, max 84.5, >50 3, CPU 396.3 ms, CPU 95.8 W, GPU 120.5 W, 3D 91.3%.
  - `ddj-2-ddnw` `20261226T190920Z-e22da64d` (texture wait 0 ms): 36.07 fps, 1% 20.91, 0.1% 13.38, max 74.7, >50 4, CPU 399.8 ms, CPU 96.8 W, GPU 119.5 W, 3D 93.3%.
  - `ddj-3-ddback` `20261226T191056Z-2182fb22` (control `ddback`, no extra switches): 35.93 fps, 1% 20.19, 0.1% 14.05, max 71.2, >50 5, CPU 394.0 ms, CPU 95.8 W, GPU 118.5 W, 3D 92.5%.
- None improves the 0.1% low clearly; long frames still name `asleep until the card was so far` 20-54 ms, `making textures` 13-54 ms, `buffers` 5-21 ms, `handing picture over` 20-41 ms; pre-flight 350-654 ms frames unchanged. Switches stay uncommitted/OFF; not a win.
- **Repo/update check:** `git fetch official` returns HTTP 403; `upstream` GitHub is 403/DMCA unavailable. Local live mirrors checked. `tequila-live.git` has 12/24-26 native renderer commits newer than our Hustler beta 7 base that target these stutters: end-of-frame work beside next frame (`336bcac2`, `overlap.rs`), generated picture presented without window lock (`ca3dfe5e`), cardawake work not holding a frame (`1ebf37f6`), draw raises pipeline maker thread (`20fc856b`), copies at frame end in own lists (`39bedf30`), readback/next-frame wait reductions (`eeb9d9dd`, `e6063bd6`, `aa05460d`), longer-frame diagnostics (`3f21f907`, `064cb307`, `3c5e04d6`). Web search also showed Hustler AMD beta 7.1 (FSR FG ghost shadow fix, faster local shaders; not a stutter fix) and Fidelity-Hustler-6 (Dec 24: log write no longer holds frame, readbacks a frame later, fade-in shaders prepared) and Vodka-AMD 0.9.3 notes. These newer ports are the next source of ready-made stutter fixes to inspect/port into `vodka092`; our current base lacks them.
- **User direction (12/26 ~16:05):** start/mid-run stutters are CPU-caused (GPU utilization drops exactly then); streaming should be GPU-side/DirectStorage or non-blocking, and a lower LOD/unloaded texture is preferable to a stutter. Direct renderer currently uses its own CPU readers/decoder and `Files::now` waits; no DirectStorage GPU decompression path exists in `hustler-pc`. Treat non-blocking streaming / lower-detail fallback as the main next work, plus porting small ready fixes from the newer local Tequila native history.


### 2026-12-26 ~16:17-16:26 local: reading-threads port from Fidelity/Hustler, sweep `ddk`, gate OFF, handoff
- Cloned Fidelity (`https://git.gtahub.st/808squigg/Fidelity`, branch `claude/slow-textures`, shallow, in `@HOME@\AppData\Local\Temp\opencode\fidelity-slow`) and inspected newer `crates/hustler-pc` commits (Dec 24-25) not in our Hustler AMD beta 7 base. Ported two read-thread commits (`c82f4d5` + `9cf3a97`): first reader group (2-6) plus optional lower-priority threads behind the rest of the process (`pc-reads-N`, normal priority during actual unpack, below-normal while waiting), parameterized by `Threads::of(asked, processors, memory_GiB)`, behind threads help with urgent reads only when >first*32 urgent are waiting. Changes in `system/reads.rs`, `system/mod.rs`, tests; `dev.sh check` and `pc reads` pass (18 passed, 3 ignored).
- Measured while behind threads were still default-on (quick build 1CFE82D7; `pc-reads` = 6 first + 18 behind; log confirm reads 312,308/33,960 behind = 10.9% and 326,942/33,106 = 10.1%):
  - `ddk-1-ddback` `20261226T191803Z-84c3f0fe`: 35.21 fps, 1% 17.45, 0.1% 11.14, max 89.8, >50 6, CPU 416.8 ms, CPU 96.6 W, GPU 118.5 W, 3D 90.3%.
  - `ddk-2-ddr0` (`LARP_DSTORAGE_WORKERS=6`, eager off) `20261226T191941Z-5551afe2`: 32.64 fps, 1% 18.46, 0.1% 8.79, max 113.8 (>100 1), >50 6, CPU 423.8 ms, CPU 97.3 W, GPU 117.5 W, 3D 93.8%.
  - `ddk-3-ddback` `20261226T192119Z-cbb6e8ea`: 33.29 fps, 1% 19.26, 0.1% 8.48, max 117.9 (>100 1), >50 4, CPU 409.0 ms, CPU 95.7 W, GPU 115.0 W, 3D 94.4%.
  - `ddk-4-ddr0` `20261226T192255Z-37cac46a`: 35.48 fps, 1% 19.90, 0.1% 15.53, max 64.4, >50 5, CPU 403.6 ms, CPU 96.9 W, GPU 120.5 W, 3D 90.9%.
  All four complete; averages below earlier runs and no clear gain from extra readers; `ddr0` vs `ddback` split by run-to-run scatter. Not validated.
- Gate: behind-reader threads are now **off unless `LARP_PC_READ_BEHIND=1`**; default is old single group of `(processors/4).clamp(2,6)` readers. Memory passed to `Threads::of` corrected from bytes to GiB (so 64 GiB PC gives 6 first + 10 behind when enabled, the 24-thread run above was due to the bytes bug).
- New quick build `B86D0533` (`bin\larp-134-v7dq.exe`, symbols `xperf\pdb-v7dq-B86D0533`, pipeline cache prepared via `direct_prepare.ps1`, 4 s). No lap was run on this gated build; default behavior matches previous old reader group.
- Commits local only on `v7/092`: `f803add1` (streamed pre-back mapping, opt-in) and `f3cd7e65` (opt-in knobs: `LARP_PC_HEAP_AHEAD_MB`, `LARP_PC_TEXTURE_SPARES`, `LARP_PC_TEXTURE_WAIT_MS`, `LARP_PC_READ_BEHIND`; all default OFF/old behavior). Not pushed. Working tree clean.
- **Handoff state:** installed play build `bin\larp-134-v7tq.exe` 431A8C51 untouched; `bin\larp-134-v6.exe` 121B4579; V5 `A43627E8`; Latest quick candidate `B86D0533`. `guard.py` silence threshold changed 10 -> 25 s (backup `@WORK@/old\guard-before-20261226-1527.py`); `ab_interleave.ps1` has added settings only (`dd256,dd128,ddback,ddbase,ddbpin,ddspan,ddah,ddnw,ddr0`). Trace files `ddb-1-ddback`, `ddi-1-ddspan`, `ddh-1-ddspan` unpacked (`pkl`/`dxg.gz`), raw ETLs deleted.
- **Next agent should:** (1) read the copied newer Fidelity commits (`3795f98` log thread, `42be16c` fade pipelines, `b08dcc6` rows later, `c872d46` memory writes last, `9cf3a97` read threads) and newer Tequila native commits (`336bcac2` overlap end-of-frame, `ca3dfe5e` present without window lock, `1ebf37f6` cardawake no frame hold, `20fc856b` pipeline raise) and port the small ones with tests; (2) keep attacking start/mid-run 0.1% frames: trace shows flight-start 84.5 ms with 39.7 ms `sleeps for the card` + next frame 39.9 ms Present block, plus 20-54 ms `making textures`/`buffers`/texture heap bursts; (3) redesign file reading/texture creation to be non-blocking (or GPU/DirectStorage decompression) with lower-LOD/unloaded fallback instead of waiting; (4) fix PresentMon capture (no `pm-*.csv` produced this session; Virage presents used instead) before final comparison; (5) only after quick build beats play build across 3 laps and pictures night/day/motion match, do fat LTO/PGO.


### 2026-12-26 ~17:00-17:25 local: the skip where the camera begins to move (commit 1621ae6e, quick build 76582B9B)
- **Seen in all 16 runs looked at:** the worst frames lie 0.3 to 0.9 s after the flight begins (62 to 211 ms). Traces from before the flight: `cs1` (old, B86D0533), `cs2` (9BC960D8), `cs3` (76582B9B); `lap_start_trace.sh <setting> <tag>` makes one.
- **Three causes, each with its switch:** (1) `residency_update` asleep ~340 times for `Files::books` (36 -> 9 ms; `LARP_PC_BOOKS_LOOK_US`); (2) shadow maps made on a recording thread, 13 to 33 ms (`LARP_PC_TARGETS_AHEAD`); (3) the largest: 300 to 420 MiB of new streamed memory in half a second, heaps and mappings one after the other in Windows' one paging queue, the drawing queue waiting for all of it (idle 50 ms) (`LARP_PC_POOL_AHEAD_MB`, default 512, 0 = old).
- Off the game (`what_mappings_cost_until_they_are_done`): Windows needs ~48 us for each stretch of tiles, however short; 512 tiles in one stretch 3.5 ms, here and there 25 ms; a heap of 32 MiB 4.5 ms. So whole heaps are laid behind the pool ahead of need, on a mapping queue nobody waits for.
- **Correction to the port ledger, lines 105 and 106** (`d0ab5baa`, `95a19ebc`, "not needed as code"): they were needed. Direct drawing had the same lock fight; now it has its own version of both.
- **Sweep cs4, nine laps, one sweep, quick build against the full play build, fast-drive-short night 720p/1440p, 2.30 GHz** (cs4-5 ended with exit 3 but has the whole flight):

| | real fps | 1% low | 0.1% low | worst, first 2 s | over 50 ms | CPU a frame | CPU W | GPU W | load | busiest | card memory |
|---|---|---|---|---|---|---|---|---|---|---|---|
| fixes on (`ddback`) x3 | 36.8 | 24.6 | **20.2** (19.6/21.7/19.3) | 41, 46, 44 ms | 1, 0, 1 | 393 ms | 96.6 | 121.5 | 47% | 74% | 13.5 GB |
| fixes off (`ddwas`) x3 | 36.6 | 20.6 | 10.8 (9.5/8.4/14.6) | 103, 120, 69 ms | 3, 3, 4 | 391 ms | 96.3 | 121 | 46% | 74% | 12.6 GB |
| play build v7tq (`ta1`) x3 | 37.6 | 26.4 | 19.6 (17.2/19.9/21.7) | 58, 42, 43 ms | 2, 1, 0 | 469 ms | 102.4 | 123.5 | 56% | 78% | 11.4 GB |

- The owner sees and feels what is left (27 -> 41 to 46 ms). Next there: the render thread waits for its slowest recording worker and makes the views of new textures itself.
- **Offloads asked about by the owner:** DirectStorage's unpacking on the card: unpacking is ~50 ms of CPU a second in the drive = 1.3 ms of ~390 a frame, its formats are GDeflate and Zstd (the game has zlib and BCPack: all of it would have to be packed anew), the card is at 90 to 95%: not worth it. TrueAudio Next convolves, two thirds of our sound time is Opus decoding: no. AES marks: in use on the older path. Async compute for the game's own work: to be tried in direct drawing.

- **Correction, for everybody who reads traces:** `QueuePacket/win:Info` comes again for a packet that a present cut into. `late_holes.py`, `card_window.py`, `hole_inside.py` took the last one, so the card seemed idle while it worked. Fixed 12/26 17:30 (the first one counts). Earlier sums of "late holes" (3.5 s in 13 s, 637 ms in 1.45 s) are far too high. Right for `cs3` (direct) and `tat-1-ta1` (play build), `card_frame.py`: the drawing queue works 28.6 of 29.6 and 27.7 of 29.4 ms a real frame, idle 1.1 and 1.7. **The card's work sets the pace, not a chain of the processor's.**
- CPU of a direct frame by who spends it (`cost_map.py`, `cost_title.py`, cs3 5 to 12 s, 387 ms): the title's code 201 (spread thin: its 50 hottest places 13%, 1,000 hold 59%), ours 94 (recorder about 73 with what it calls), kernel 41 (27 of it the tracer walking stacks), AMD's driver 20, sound 11.
- The card (timed lap 08bea3ef): 23.4 ms in ~1,140 kinds of work, 4 ms of it in 1,087 kinds too small to name; 68 lists, 120 W of 200. Guess, not proven: barriers between small pieces run the units empty. Next: which barriers between lists and dispatches are not needed, and the title's own async compute (`LARP_SUBRENDER_WORKERS=5` leaves it on; 6 and more turn it off) in direct drawing.
- **Play script (user's wish, 17:35):** `bin\manual.ps1` starts direct drawing: `larp-134-v7dg.exe` once the full build is there, the quick `larp-134-v7dq.exe` (0A648395) until then; `-Old` starts `larp-134-v7tq.exe` as before. Before: `@WORK@/old\manual-before-direct-20261226.ps1`. NOT done: pictures by day, night, motion; any drive at 4K. The reserve behind the pool stops while under 1.75 GB of the card is free (commit 41b9710b).
- Full build v7dg (fat LTO, one unit, no PGO) of 41b9710b started 17:35 under `behind_game.py`: idle priority, last core only while the game is open.

### 2026-12-26 ~17:35-17:50 local: full build of direct drawing; barriers measured off the game
- **`bin\larp-134-v7dg.exe` F04B0224** (commit 41b9710b; fat LTO, one unit, native, no PGO; 14 min; 0 WHEA; copy in `@WORK@/old`, symbols `xperf\pdb-v7dg-F04B0224`), pipelines prepared (4 s). `manual.ps1` picks it now. **Not driven yet**: the owner plays, no test runs.
- **Barriers** (`what_barriers_cost`, `what_waits_cost`; repeat to 0.01 us): a wait costs the card 8 to 9 us behind large dispatches (it runs empty), 3.9 behind a small one with everything for everything, 2.0 with programs' writes alone. A real frame has ~1,000 barrier calls with ~1,750 changed layouts (cs4-7, last stretch). Commit 62794ae1: the engine's own waits are for programs' writes only (`LARP_PC_WAIT_PROGRAMS=0`: as before); expected 1 to 2 ms of card time a frame, NOT measured in a drive. The log's new line "waits:" counts the kinds.
- Textures: in the drives of cs4 with the fixes a frame waited for one 0 to 2 times in a whole lap (10.8 ms in all): waiting is not what is left, making them is (150 ms over all threads in the 5 longest frames of cs4-7), and buffers (46 ms).
- Next, once laps are allowed: (1) v7dg against ta1, three laps each; (2) quick build of 62794ae1 with and without `LARP_PC_WAIT_PROGRAMS=0`; (3) `LARP_SUBRENDER_WORKERS=5`, the title's own async compute in direct drawing; (4) pictures.

### 2026-12-26 ~17:51-17:56 local: DIRECT DRAWING BROKEN in play at 4K (v7dg F04B0224); play build put back
- User played v7dg through `manual.ps1` at 3840x2160 (render 1920x1088, FSR performance, XeSS 2x), standing on foot at night beside a car: **black and white blocks all over the picture**, on columns 64 pixels wide at 4K (32 at the render size), stretched down to ~250. Evidence: `@WORK@/old\broken-picture-4k-20261226` (2 pictures, log, settings). The log has no error.
- `manual.ps1` starts `larp-134-v7tq.exe` again; `-Direct` starts direct drawing, for tests only. The game was closed cleanly and started again with v7tq at the owner's word.
- Ruled out by reading: settings (same as the test laps' but for the overlay; depth of field off in both), the refused replacement `2561af95` (particles; refused with v7tq too). NOT known: whether 4K, the 1088 lines, fat LTO, the scene, or a commit since 8240a1e1 does it. The owner's picture of 17:15 (quick 76582B9B, 1440p, driving) was clean.
- **No picture of direct drawing was looked at after the commits from 8240a1e1 on. That check comes before any other lap now.** Plan: the same place on foot at 1440p and at 4K with the quick and the full build, then the renderer's contact sheet (`LARP_PC_RENDER_LOOK`, `sheet.rs`): the first pass whose result is wrong. Then switches off one by one: `LARP_PC_POOL_AHEAD_MB=0`, `LARP_PC_TARGETS_AHEAD=0`, `LARP_PC_SAME_TILES=0`, `LARP_PC_KEEP_CELLS=0`.
- **1920x1088 is meant:** `dlss.rs` `scaled_size` rounds the render size to whole tiles of 16 pixels (1080 / 16 = 67.5 -> 68 tiles), since a size that is not (1995x835) broke the picture once (#807). The same in v7tq.
- 18:0x: the owner's 4K panel has 60 Hz: with XeSS 2x the game locks at 30 real fps there, which is right (no fault). Prepared while they play, nothing run on the card: `hunt_picture.py` (a copy of the save, manual.ps1's settings, screenshots, closes itself), order of the hunt in `victory-cache\scripts\hunt_order.txt`; `LARP_PC_RENDER_SHEET=<path>` in the direct renderer (a file `<path>.ask` asks for pictures of everything a frame draws into; uncommitted). Finer textures' copies spread over frames (`LARP_PC_FINER_MIB`, 16) compile, tests not run, uncommitted.
- Fidelity's fixes of Dec 24-25 for squares (a613918 reflections' tile lists after GI Ultra, 0fc5ee0 lamp shadows, 5652730 sun shadow tiles, b19c811 decals) are other faults than ours (8 or 16 pixels, dim), but we have none of them: candidates to port after this.
- 18:20, the broken 4K picture, read off the owner's picture (`3.webp`, no run): the black boxes are 32 render pixels wide and lie on that grid, typically 128 high from any row on; the white ones fade out softly. That is a blur in two steps carrying about a hundred single bad pixels (invalid or far too bright) sideways within a group and then up and down, or the brightness grid (`CS_ComputeLuminanceBilateralGrid` fd46520032208bed, read by the tone mapping), whose cells would also lie on a grid of rows. Neither fits wholly. To look at first on the contact sheet: that grid, bloom (`CS_BloomDownsampleKaris*`), `PS_GaussianSeparable*`, `CS_*Diffusion*`, and whatever is lit before them.
- 18:50: plan for the card written: `V7-GPU-PLAN.md` (research, register check of the 90 costliest compute programs in `victory-cache\rga\direct-20261226.txt`, order of steps).
- 19:20: memory by the card's size written for direct drawing (`by_card.rs`: textures nobody shows, reserve behind the pool, targets made ready, when to stop), numbers and reasons in `V7-GPU-PLAN.md` step 7. Same laps, the driver's figure: v7tq 10.0 GB on the card, direct 12.5 (11.4 before the reserve); 1.8 GB of it are textures nobody shows. Tested without the card only; uncommitted together with the finer textures' pacing and the sheet trigger, until the tests on the card have run.
- 19:45: every queue of the card looked at one by one (`V7-GPU-PLAN.md` section 6). Direct drawing has four compute queues ready and empty.
- 20:00: correction: the high-priority engines are used by nobody; copies between textures ask for no full wait any more (uncommitted, untested on the card); list of small gains in V7-GPU-PLAN.md.

### 2026-12-26 19:10-20:15 local (real clock): registers of the direct renderer's compute programs, offline while the owner plays
(The three times above, 19:20, 19:45 and 20:00, are too late by about half an hour: the real clock was before 19:29.) Nothing here ran on the card: registers are those of the installed driver's own compiler (32.0.21045), card time is NOT measured.
- **Count** (`victory-cache\scripts\regs.py`, `rga\pack-v7g\census.txt`): 130 of the 142 compute programs of `v7g.pack` that a timed lap (08bea3ef) names, 8.59 ms a frame: none spills; 4.58 ms of it are held back by registers, 1.43 ms by group memory (ray query programs: the driver keeps 4 KB for every 32 lanes, so never more than 8 waves; fewer registers gain nothing there), the rest has all 16 waves. 49 programs (4.34 ms) fit fewer lanes than on the console.
- **Wave OR** (`WaveActiveBitOr`): the driver adds a whole-wave register on top of a count already filled to the step (129, 145, 161) and so loses a wave. New in the translator (`lower.rs` `wave_or_by_lanes`, `LARP_WAVE_OR_LOOP`): the OR collected lane by lane with scalars. In the real translator 915ed81e 145 -> 144 (6 -> 7 waves, = console). About 17 programs, 1.1 ms. Simulated (`dxsim_set.py`): 22 of 22 runs that end write exactly the same, 72 ORs with several lanes' bits among them (10 runs over the step limit in both forms).
- **a53a7977 (CS_IrradianceCache_Shade, 0.77 ms, the costliest)**: 64 wide with 214 registers = 128 lanes for a SIMD; console 256. 32 wide it has 161 to 174 = 160 lanes. Its pixel's place is held over all 45,000 instructions in eight registers though it is made of two: made again at the end, 160 registers = **192 lanes**. New in the translator: `opt/remade.rs`, `LARP_REMAKE_FAR` (values read again far below are made again there, in groups; integer steps only, exact). 2 unit tests pass.
- **17af15c4 (CS_Prop_BatchCull, 0.15 ms)**: 32 wide 61 registers = 512 lanes instead of 384. New: list of programs to run 32 wide (`by_hash.rs` `NARROW_RDNA2`, `LARP_NARROW`).
- **34fb51b8 (ScreenProbes_TemporalResolve, 0.10 ms, written by hand)**: 66 -> 64 registers = 12 -> 16 waves; simulated 20 of 20 the same.
- Tried, no gain: 940c2635 by hand 80 -> 71 (needs 64; the driver merges small recomputations in small programs), the counter of a53 without the driver's whole-wave sum (not needed).
- Uncommitted. All of it changes the older path's translations too once built (new keys, driver recompiles).

### 2026-12-26 20:10-20:35 local: registers, second part (offline, the owner plays; card time not measured)
- **Correction to the entry above:** the driver does make the values "made again at the end" once after all (all eight were still held in `a53.balz`): 161 -> 160 was chance. It needs a nought the driver cannot see (`x * (x + 1) & 1` of a scalar). With it a53a7977 goes 163 -> **153**.
- **One row instead of seven:** a light's shape has seven planes; the lighting programs read all of them before a loop and keep one in each turn = 28 registers through the light's whole work. 20-odd programs, about 2.1 ms a frame together, all held back by registers. Read one row at a picked place instead (`victory-cache\scripts\one_row.py`): a53 alone 160 -> 164 (no gain), with the hidden nought **147** (needs 144 for a seventh wave). Alone it wins no wave in 2fe07814, 5a51983c, a47d0bb7, a5dcdb5a.
- Tried, no gain: packing six long-held yes/no values into one register (153 -> 159: the driver had them in scalars).
- In the translator now: `opt/one_row.rs` (`LARP_ONE_ROW`), the hidden nought and single float sums in `opt/remade.rs` (`LARP_REMAKE_FAR`). Both only on RX 6000, each with its own switch. Risk to be timed on the card: the row is read inside the loop (a wait in each turn), and a program held back by memory gains nothing from more waves.
- **Simulation caveat:** `dxsim_set.py` on a53 (3 of 3 the same) reaches 130 of 751 blocks and none of the changed reads; it says so now. The proof for those is a unit test over all cases.

### 2026-12-26 20:42-22:25 local: registers timed on the card; 30 fps lock found and fixed; the broken 4K picture is reproducible
- **Every profile counted** (`sweep_regs.py`, 64 programs, 20 settings, 887 forms, `rga\sweep-e.txt`): lanes at once, weighted by time: old pack 269, translator now 292, the best form of each 295. Pixel programs (`ps_profiles.py`): already on their best profile.
- **Timed, ddc against ddch, two laps each in turn** (rg1-rg4: ece044ae, 84f8b814 / 5b9c8f48, 747554f8; reader `pack_lap.py`; 26 programs changed, the 115 unchanged ones +1.0%):
  a53a7977 0.755 -> **0.591 ms (-22%)**; 55679a05 CS_Tree_BatchCull 0.072 -> **0.040 (-44%)**; 34fb51b8 0.106 -> **0.093 (-12%)**; 17af15c4 0.184 -> 0.199 (+8%, taken back); the other 22 together 1.11 -> 1.11 ms: more waves gained nothing (they wait for memory). **Do not count waves as gains; time them.**
- Kept: pack `v7\v7i.pack` = v7g with those three alone (`splice_pack.py`; make-pack `--over v7g` also touched 8 programs nobody asked for, so splice). About 0.21 ms of 23.9 a frame. Commit 2997ae39 (local). 365 + 12 translator tests pass; `sources()` and `SWITCHES` were missing entries, fixed.
- **30 fps lock in laps:** the 4K 60 Hz panel at 200% is the main screen now. The process counted in Windows' scaled pixels, took the panel for 1920x1080, found the picture "larger than the screen" and gave up presenting at once (`screen.rs` `past_refresh`): held to 60 Hz, and later on the screen in play too. Fixed (`window.rs`, `LARP_PC_REAL_PIXELS=0` = before), `LARP_DISPLAY` works in direct drawing. Commit a63217d7.
- Laps open on the 180 Hz screen (`$base` in `ab_interleave.ps1`) and have their own settings (`bin\lap-settings.ini` = laps of 12/26 16:57), since the player's changes (Reflex, frame warp, TAA) went into them. **v7tq does not know `LARP_DISPLAY`: it stays on the main screen, locked at 30, so NO comparison with the play build was possible in this sweep.**
- Sweep s5, quick build 54e7a2ad, 2.30 GHz, single laps (first three disturbed by a search of mine on the last core):

| lap | pack | fps | 1% | 0.1% | CPU ms | CPU W | GPU W | longest |
|---|---|---|---|---|---|---|---|---|
| s54 | v7i | 36.5 | 23.7 | 20.2 | 400 | 98 | 124 | 49.6 |
| s55 | v7g | 36.3 | 22.8 | 21.0 | 398 | 96 | 119 | 47.6 |
| s52 (disturbed) | v7g | 35.3 | 23.2 | 20.8 | 417 | 100 | 117 | 48.0 |
| s53 (disturbed) | v7i | 35.5 | 23.7 | 19.7 | 421 | 100 | 118 | 50.7 |
  The pack is within the noise of fps. Goal not met.
- Renderer tests: 393 pass one at a time (`--test-threads=1`; in parallel 27 fail for want of low addresses); 2 fail that were not touched: `quad_mask.dxil` against its source, white 519 against 520. Commit 70439f99.
- **Broken 4K picture: reproduced** with the quick build 048da969, by day, standing, 1 minute, pack v7g (`shots-hunt\quick4k`). So not fat LTO, not night, not the scaled window. `half_ballot.py`: 6,525 programs, 1,013 with ballots, NONE reads half of one: that cause is out. `hunt_picture.py` goes through the start menu by itself now (`LARP_AUTO_ENTER` in direct drawing).
- Sheets at 4K and the same scene at 1440p were started twice; the window was closed from outside each time (somebody was at the PC): stopped. Next: `hunt_picture.py sheet4k larp-134-v7dq.exe --stay 12 --sheet`, then `quick2k ... --res 2560x1440`, then the switches in `hunt_order.txt`.
- A 560 s limit of mine cut off the first hunt: `larp-134-v6.exe` was the test build for some minutes, put back (121B4579).

### 2026-12-26 22:25-23:00 local: the broken 4K picture, narrowed down off the game (no run; the owner is at the PC)
- **Correction:** stage 0 in a pack is a pixel program's form WITH THE QUAD MASK, stage 2 the usual one. The pixel counts of this evening (`ps-v7g.txt`, `ps-prof.txt`) were of stage 0. Counted again (`ps2-v7g.txt`, `ps2-prof.txt`, scripts fixed, the old ones in `@WORK@/old\ps-stage0-20261226`): no other profile gains a step for the five costliest, 3ec62eca 384 -> 448 lanes (0.021 ms). **New:** d4f7cbbb (PS_TexturedDeferred, 0.135 ms) in V7's hand-written form takes 146 registers (192 lanes), the plain translation 124 (256): time it without the hand-written one.
- **Clean run to compare with:** 1295e43a / 1a0b63aa (11:52, 11:54, 1440p, night drive, FSR 4.1.2). Looked at one picture of ddD (s057): clean. The first broken session (v7dg = 41b9710b, 17:51) had taa 0, Reflex on, no frame warp: **those three are out.**
- **Out: the upscaler.** New test `what_bad_pixels_leave_in_the_larger_picture` (1920x1088 to 3840x2160, versions 4.1.2, 3.1.6, 2.3.4): one bad pixel (no number, endless, 60000, in colour, depth or motion) leaves 6x6 at most in 3.1.6; the blobs are 240 high. (4.1.2 turns the whole looked-at part dark from one endless pixel.)
- **Out: the relaxed waits** (62794ae1): v7dg was made before them. **Out: reused memory of targets:** each has memory of its own, zeroed. **Out: the hand-written PS_Composite:** the pack has the translation without the vignette.
- **What the pictures say** (`quick4k-1..4`): most blob edges are one OUTPUT pixel sharp, so they come after the upscaler; most lie on 4 modulo 8, so they come from a picture of 1/8 of the output (480x270) read with a filter; the commonest places are 4 to either side of a multiple of 64, so whole blocks of 8x8 of its pixels are bad; narrow sideways and about 30 of its pixels high, so they come BETWEEN the sideways and the up-and-down blur.
- **Likely place (not proven):** the averaged brightness of local exposure, which `PS_Composite` 7c649c42 multiplies the finished picture by (`avgTex`): one bad value there makes black or white of everything under it. The passes: PS_GaussianSeparableHorizontal a5a79f92 / Vertical b084b0f9 or their like. Bloom and glare (PS_GlareBlurPass_0..7) read the same way and are not excluded.
- Ready: `bash victory-cache\scripts\hunt_4k.sh all` (sheets at 4K, 1440p, no frame generation, FSR 4.1, the pack of before 12:16, the memory switches; about 10 minutes). Only when the owner says the PC is free.

### 2026-12-26 23:15 local: V7's hand-written shaders against the plain translation (off the game, `hand_or_not.py`, `rga\hand-or-not.txt`)
- 95 hand-written compute programs: 55 are the plain translation in v7g already (the ray-tracing ones left out), 40 differ. By lanes: 12 have FEWER than the plain one (a25ed0e3 512 against 1024, 0.121 ms; 7c1419b5, 926c46ba, e4a9f58e, 1f1fbd86, b1eb5db3 and others not seen in a timed lap), 5 have more, 23 the same. Pixel: d4f7cbbb 192 against 256 (0.135 ms).
- Counts are no proof. `v7\v7p.pack` = v7i with all of them plain but 34fb51b8 (`choice-p.txt`; every row checked). Next, when laps are allowed: `ddci` and `ddcp` two each in turn (timed), `pack_lap.py choice-p.txt`; keep of each program the faster form.

### 2026-12-26 22:40-23:36 local: THE BROKEN 4K PICTURE IS FIXED (cause proven by switches; quick build 931aec7b; the owner was away, PC idle)
- **Correction:** the runs of 22:20 were closed by the owner because their window did not come up and could not be opened, not to have the PC back.
  Window now: put above the others once without the keys (`on_top`; Windows refuses the front to a program nobody started by hand), and has the two
  styles the taskbar needs to make it small and bring it back. Unit test. Commit 0328fb43.
- **Cause:** a barrier. Since 0a7e05a4 (12/26 13:12) targets stay packed between passes (home = `GENERIC_READ`, and formats of one channel of 16 bits are
  packed at all). Behind a target the barrier said access `COMMON` ("anything"); this card then let the next pass read before all was there. Seen in the
  averaged brightness (tex654/655, R16F 480x270: values -2914 to 2444), blurred to and fro by four draws (a5a79f92, b084b0f9), by which PS_Composite
  7c649c42 multiplies the finished picture. In the sheet a smear is cut off straight at a block's edge: neighbouring waves read the same picture differently.
  The guess of the log above (averaged brightness) was right; the pack, hand-written shaders and exact maths were NOT the cause.
- **Runs, 4 pictures each, one place by day, 3840x2160 (bad edges counted by `streak_scan.py`):**

| run | switch | picture | fps standing |
|---|---|---|---|
| old4k, new4k | pack v7g, v7x | broken | - |
| nofg4k, fsr4k, mem4k, unch4k, cells4k, back4k, check4k | frame generation off; FSR 4.1; memory; `LARP_HEAP_UNCHANGED=0`; `LARP_PC_KEEP_CELLS=0`; `LARP_PC_BACK_STREAMED=0`; checker | broken | 37.5 |
| quick2k | 2560x1440 | clean | - |
| home4k | `LARP_PC_HOME=common` | clean | 32.6 |
| formats4k | `LARP_PC_FORMATS_ALL=1` | clean | 36.6 |
| r16fix | only one-channel 16-bit targets not packed | clean | 37.7 |
| readsfix | barrier says "read and copied from" | clean | 37.6-38.0 |
| asbefore | same build, both off | broken | 37.3-38.0 |
| fixed1, fixed2, fixedx | **the default now**, packs v7g, v7g, v7x | clean, 12 of 12 | - |
  Commit 3f6f7b2f (`LARP_PC_HOME_READS=0`: as it was).
- **Pack v7x** (make-pack, 226 s): the author's `amd-choice.txt` (24 Dec, RX 7900 XT) with all else ours and ALL compute without the fast maths; his note:
  "some keep from frame to frame what once was no number". Our v7g used the fast maths everywhere. Being timed (`ddcx`).
- **Reflections flicker on the PLAY build (v7tq), user's pictures of a glass table: open.** Ported meanwhile: recompdev/tequila 7211fc13 (light of a full
  reflectance finite; `LARP_FINITE_MIRROR`), commit 1d500c6b, 367 + 12 tests pass; it is not proven to be this flicker. Fixes of other projects already in our tree:
  mirror weights (#3543), A1 order (a3d61e3), night glass (#5123), lane number below 32 (#141/#2257). Glass shaders of ours to try without:
  36f04a4ed0ad1d9b (CS_GatherAlphaVBuffer_WithFar), 34fb51b8a0312e82, a1bf269d5b19f025.
- **RDNA 2 tuning list:** 77 lines, applied to the whole family by chip number (RX 6600 73FF, 6700 73DF, 6500 743F, 6800 73BF). That it was picked with an older
  translator was checked tonight: 64 programs, 20 settings, 887 forms compiled again; three gains, all in v7i.
- **RAM:** in the play session of 17:55 the PC's RAM in use was 41 GB after a minute, 37 after an hour (29.4 before the game). Nothing logged the game's own share;
  `ohm_snap.ps1` does from now on (last three columns; before-copy in `@WORK@/old`).

### 2026-12-26 23:36-23:50 local: sweep px1, three shader packs, fixed quick build 931aec7b, fast-drive-short, 2.30 GHz, 1440p, two laps each in turn
| lap | pack | fps | 1% | 0.1% | CPU ms | CPU W | GPU W | longest | over 50 ms |
|---|---|---|---|---|---|---|---|---|---|
| 1, 6 | v7i | 35.6, 34.9 | 20.6, 21.0 | 11.2, 9.3 | 416, 419 | 97 | 117, 114 | 89.6, 107.6 | 4, 2 |
| 2, 5 | v7p (hand-written ones plain) | 35.9, 35.3 | 23.8, 23.4 | 17.4, 15.1 | 404, 422 | 97 | 120, 115 | 57.6, 66.1 | 1, 1 |
| 3, 4 | v7x (author's list, all compute exact) | 33.9, 34.9 | 18.0, 21.7 | 12.5, 17.5 | 420, 419 | 97 | 126, 127 | 79.8, 57.0 | 12, 3 |
- **Exact maths everywhere costs 1.7 ms a frame** (125 unchanged compute programs 6.82 -> 8.50 ms): v7x is out. Exact only where a program keeps its result from frame to frame would be a list of its own; not made.
- **Hand-written against plain (v7p against v7i; unchanged programs +0.2%):** plain is faster in a25ed0e3 0.102 -> 0.078, f22a76fc 0.216 -> 0.208, 36f04a4e 0.174 -> 0.168, b1317a69 0.074 -> 0.068,
  3592426e 0.099 -> 0.096, 940c2635 0.112 -> 0.109 (0.05 ms together); hand-written stays in 0908c3a8 (+42% plain), f0c91b4d (+21%), b58eb3ca (+10%), 2dc364df. Pack **v7k** = v7i with those six plain (rows checked).
- **Worse than at 22:00 (s54, s55: longest 48-50 ms, 0.1% 20-21, CPU 398-400 ms) in ALL packs:** longest 57-108 ms. In between: 70439f99 (finer textures in steps, memory by the size of the card)
  and tonight's fixes. Long frames: up to 1950 textures made in one, sleeping for the card, handing lists over 51 and 84 ms; card memory 13.0-13.2 GB. Suspect: 70439f99; not proven.
  Next: `ddk0,ddkm,ddkf,ddkb` (v7k; as it is, `LARP_PC_BY_CARD=0`, `LARP_PC_FINER_MIB=0`, both), prepared. Goal not met; no lap of the play build (main screen is the 60 Hz panel).

### 2026-12-26 23:55 local: the longer frames, looked at in the logs (no run)
- All laps of the evening with one yardstick (`metrics_direct.py`), only those not held at 30 fps: BEFORE (five laps, 21:50-22:03) longest 53.9, 48.0, 50.7, 49.6, 47.6; AFTER (six laps, px1) 89.6, 57.6, 79.8, 57.0, 66.1, 107.6.
  No overlap, so it is no chance of two good laps.
- In the long frames of the renderer's log the time for making textures is the SAME (before 158-325 ms a lap, after 154-286). What grew in the bad laps: sleeping until the card was so far (before 58-133, after up to 203 and 213)
  and handing lists over (before 5-14, after 67 and 89, nearly all of it one call of 51 and one of 84 ms). So the "1950 textures" of the entry above are not the difference.
- Suspects: 70439f99 (less is kept by card size: about 1.1 GB for 1.8; finer in steps; a copy between textures no longer waits for everything) and also tonight's barrier 3f6f7b2f.
- Prepared: `-Order ddk0,ddkh,ddkm,ddkf,ddkf,ddkm,ddkh,ddk0` (as it is; `LARP_PC_HOME_READS=0`; `LARP_PC_BY_CARD=0`; `LARP_PC_FINER_MIB=0`), 8 laps, about 14 minutes. Waiting for the owner's yes.

### 2026-12-27 00:00-01:15 local: the skip when the camera begins to move; the batch list worked through in code (no game run after 00:20)
- **Laps before that** (quick build v7dq of 93c788db, fast-drive-short, 2.30 GHz, single laps): ls1 ddk0 33.7 fps, 1% 22.4, 0.1% 19.2, longest 52, 440 ms CPU, card 22.0 + 7.4 ms; ls2 ddkh 34.1 / 24.0 / 22.0,
  45, 436 ms, 21.9 + 7.3. One start with live switches (20261227T031300Z-196d105c): as it is 34.5 / 21.9 / 17.2, longest 58, 19 frames over 42 ms; texture wait 0: 35.5 / 24.7 / 19.1, 52, one frame;
  `HOME_READS=0`: 35.0 / 23.3 / 20.9, 48, seven. No proof for either: the first lap after a start is always the worst.
- **Cause of the skip at the start (trace cs3, 2.7-3.2 s):** texture jobs of the title on its render thread, 15-18 ms in single frames; buffer writes stay flat. Now at most 3 ms a frame (7e0670b1, after LMB), and new textures
  are cheaper. OPEN: a single job is never cut; the log now says how long the longest is (ef282318).
- **Done, all off the game so far** (tests with contents, 401 pass; the two that fail failed before and are not touched): structures for rays beside the graphics queue 0f0074ae; recorder works out only what changed 03b92bdf
  (bench 1690 -> 1215 ns a dispatch); a view for one draw made once a list 4018466e (2,500 a frame, 7 of 10 repeat); lighter waits 88e6381a (about 0.7 ms of the card by counts x bench).
- **Counted in a frame:** 830 barriers (312 waits for programs alone, 209 with layouts, about 200 for everything), 1,700 changes of layout, 5,300 draws with arguments from memory, half of them with nothing to draw.
- **Wrong turns, so that nobody takes them again:** (1) "a target home and back takes 40 us" is the OLD home layout; today's takes 1.4. (2) A barrier wording that looked as if the card did not wait at all: with work between the
  barriers it waits and is no cheaper. (3) "800-900 draws whose counts nobody but the processor writes" came from my guess at how long the card's ranges are: the counts lie in one block the card fills. `LARP_MESH_RECORDS` stays off.
  (4) LMB's box, pose and look-up rewrites are not among its own defaults; its occlusion code was tried here as B42 and is neutral without AVX-512.
- **Next, one quick build:** one start, six laps, all new things on against all off (`RAYS_BESIDE`, `TEXTURE_JOBS_US`, `WAIT_COPIES`, `HOME_SHADING`, `WAIT_ENDS`), a listing with the new `WAIT` notes, a lap with processor counters.

### 2026-12-27 01:34 local: session n1, 7 laps in one start (written by session.py), setting ddk0, run 20261227T042632Z-16efe54d: everything new of the night against the same build with it all off
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | new | 36.4 | 26.2 | 21.7 | 46.1 | 0 | 406 | 20.6 | 27.8 |  |
| 2 | old | 36.3 | 24.7 | 19.8 | 50.4 | 2 | 409 | 20.6 | 27.5 | waiting for textures 18, asleep until the card was so far 12, buffers 10 |
| 3 | old | 36.5 | 25.8 | 23.9 | 41.8 | 0 | 409 | 20.7 | 27.6 | making textures 20, buffers 17, handing lists over 0 |
| 4 | new | 36.0 | 25.8 | 22.3 | 44.8 | 0 | 413 | 20.5 | 27.9 | making textures 11, buffers 11, handing lists over 0 |
| 5 | new | 36.1 | 23.1 | 15.3 | 65.3 | 2 | 411 | 21.1 | 27.6 |  |
| 6 | old | 36.1 | 26.1 | 23.1 | 43.2 | 0 | 412 | 20.7 | 27.8 |  |
| 7 | old | 36.5 | 26.1 | 24.5 | 40.8 | 0 | 403 | 20.6 | 27.7 |  |
- **new** (as it is; 3 laps): fps 36.16, 1% 25.0, 0.1% 19.8, longest 52.1 (worst 65.3), >50 2, CPU 410 ms, card 20.70 + 7.08 ms
- **old** (LARP_PC_RAYS_BESIDE=0, LARP_PC_TEXTURE_JOBS_US=0, LARP_PC_WAIT_COPIES=0, LARP_PC_HOME_SHADING=0, LARP_PC_WAIT_ENDS=1; 4 laps): fps 36.35, 1% 25.7, 0.1% 22.8, longest 44.1 (worst 50.4), >50 2, CPU 408 ms, card 20.65 + 7.02 ms

### 2026-12-27 01:46 local: session n2, 7 laps in one start (written by session.py), setting ddk0, run 20261227T043858Z-c231b2aa: everything new of the night against the same build with it all off (n1 again: there the switches never reached the game)
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | new | 36.0 | 24.5 | 19.4 | 51.6 | 1 | 409 | 20.9 | 28.1 | making textures 44, buffers 10, handing lists over 1 |
| 2 | old | 36.1 | 24.4 | 21.6 | 46.2 | 0 | 406 | 22.9 | 27.7 | buffers 110, making textures 107, waiting for graphics programs 10 |
| 3 | old | 35.7 | 24.2 | 17.3 | 57.8 | 1 | 401 | 22.8 | 28.1 | making textures 53, buffers 48, pages 2 |
| 4 | new | 35.9 | 22.6 | 21.3 | 46.9 | 0 | 410 | 20.8 | 28.1 |  |
| 5 | new | 36.7 | 24.6 | 20.8 | 48.1 | 0 | 403 | 20.5 | 27.9 |  |
| 6 | old | 36.1 | 24.4 | 21.5 | 46.4 | 0 | 412 | 23.0 | 27.8 | making textures 33, buffers 15, handing lists over 0 |
| 7 | old | 36.0 | 16.7 | 2.8 | 358.5 | 1 | 405 | 22.6 | 27.9 | making textures 70, buffers 54, asleep until the card was so far 28 |
- **new** (as it is; 3 laps): fps 36.20, 1% 23.9, 0.1% 20.5, longest 48.9 (worst 51.6), >50 1, CPU 407 ms, card 20.75 + 7.25 ms
- **old** (LARP_PC_RAYS_BESIDE=0, LARP_PC_TEXTURE_JOBS_US=0, LARP_PC_WAIT_COPIES=0, LARP_PC_HOME_SHADING=0, LARP_PC_WAIT_ENDS=1; 4 laps): fps 35.97, 1% 22.4, 0.1% 15.8, longest 127.2 (worst 358.5), >50 2, CPU 406 ms, card 22.87 + 5.03 ms

### 2026-12-27 01:55 local: two sessions compared nothing; the real comparison; larp-more-better's functions measured off the game
- **VOID: session s1 (run 20261227T031300Z-196d105c, "texture wait 0" and `HOME_READS=0`) and session n1 (run 20261227T042632Z-16efe54d).** `bench-virage.ps1` clears every `LARP_*` setting it is not handed, so
  `LARP_PC_LIVE` never reached the game: all laps flew the same settings. Nothing about texture wait or `HOME_READS` follows from s1. As plain laps of build v7dq they stand (n1, seven laps: 36.0-36.5 fps, 403-413 ms).
  Mended: `ab_interleave.ps1` hands the file on; `session.py` reads "live switches:" in the game's log after each turn and ends the run within seconds if it is not there.
- **Session n2 is the real one** (table above, each turn seen in the log; lap 7 is the listing's, its 358 ms frame is that): the night's changes on against off:
  card WORK 20.75 against 22.87 ms a frame (-2.1), pauses 7.25 against 5.03 (+2.2), fps 36.2 / 36.0, CPU 407 / 406 ms. Longest frame without lap 7: 51.6 against 57.8, one over 50 ms each. Quick build, single laps.
- **What that says:** the engine's threads wait for the card 0.09 ms a frame (1,450 ms in 15,900 frames). The PROCESSOR sets the pace at 36 fps, the card stands idle 5-7 ms a frame. Card work saved is idle time and watts today, not
  fps; it counts once the processor is quicker, and at higher resolutions.
- **Second hardware threads (user's question):** trace cs3, 4-13 s: of a core both threads run 13 % of the time, one 65 %, none 21 %; first threads 64 % busy, second 29 %. 16.6 threads run at once on average. Threads ready
  to run wait 6 us (middle), none over 100 us: nobody lacks a processor. About 18 threads do nearly all the work (title job workers, recorders), at 52-74 % each. More or more eager workers were tried on 12/26: CPU 558 -> 610-630 ms, no fps.
- **LMB's functions, off the game** (`runners/lmb-bench`, their code against the title's from the image, same results in all 26 comparisons of theirs), change of time a call: `5283bf0` -21..-24 %, `4de98b0` with `4de9760` -17..-19 %,
  `52836e0` +4..+6 %, `4e94350` -7 % outside, +5..+8 % cut, `4e8f440` -38 %, `1d7580` -30 %, `4e3c0e0` -8..-25 %, `4da5ae0` -4 %, `4da5740` -7 %.
- **But it hangs on what comes in:** with triangles of my own mix `5283bf0` is 30 % SLOWER (171 -> 222 ns), `4e3c0e0` only 3 % quicker. So the five candidates are in V7 (1b9220e0, `title_opt/borrowed.rs`, live
  `LARP_TITLE_BORROWED=<bits>`), and a recorder writes the game's real calls down (`LARP_TITLE_TAKE`, `LARP_TITLE_TAKE_TO`) to be replayed off the game: test `borrowed_on_what_the_game_asked`.
- **Found by our own test:** `5283bf0` of theirs is not the same to the bit when a triangle has numbers that are none (it skips places the title writes, which wipe them out). Such triangles go to the title's code in ours.

### 2026-12-27 01:58 local: session n3, 4 laps in one start (written by session.py), setting ddk0, run 20261227T045419Z-131e9fc0: processor counters in lap 1; from lap 2 on the borrowed functions' real calls are written down; laps 2 to 4: borrowed on against off
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | new | 34.6 | 21.4 | 17.5 | 57.3 | 3 | 419 | 20.8 | 29.1 | making textures 18, making what is drawn into 11, buffers 10 |
| 2 | old | 36.3 | 25.0 | 23.4 | 42.7 | 0 | 405 | 20.6 | 27.8 | buffers 5, memory from Windows 2, making textures 1 |
| 3 | old | 36.6 | 26.1 | 24.1 | 41.5 | 0 | 406 | 20.6 | 27.6 | buffers 5, making textures 2, pages 0 |
| 4 | new | 36.3 | 24.5 | 22.1 | 45.2 | 0 | 405 | 20.8 | 27.7 | making textures 13, buffers 12, pages 0 |
- **new** (LARP_TITLE_TAKE=1; 2 laps): fps 35.45, 1% 22.9, 0.1% 19.8, longest 51.3 (worst 57.3), >50 3, CPU 412 ms, card 20.81 + 7.63 ms
- **old** (LARP_TITLE_TAKE=1, LARP_TITLE_BORROWED=0; 2 laps): fps 36.44, 1% 25.5, 0.1% 23.7, longest 42.1 (worst 42.7), >50 0, CPU 406 ms, card 20.63 + 7.08 ms

### 2026-12-27 02:03 local: session n4, 3 laps in one start (written by session.py), setting ddk5, run 20261227T045935Z-94402a2e: the title's own async compute passes (five recorders in place of eight); jobs noted for 8 s of lap 1
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | async | 29.2 | 20.4 | 17.6 | 56.9 | 5 | 414 | 19.0 | 34.1 |  |
| 2 | async | 29.5 | 21.1 | 18.5 | 54.0 | 2 | 410 | 19.0 | 34.7 |  |
| 3 | async | 25.3 | 16.2 | 13.0 | 76.8 | 59 | 433 | 20.0 | 39.0 | handing the picture over 468, buffers 62, waiting for textures 52 |
- **async** (as it is; 3 laps): fps 28.00, 1% 19.3, 0.1% 16.4, longest 62.6 (worst 76.8), >50 66, CPU 419 ms, card 19.33 + 16.61 ms

### 2026-12-27 02:06 local: session n5, 3 laps in one start (written by session.py), setting ddk0, run 20261227T050318Z-f6804fbe: as today (eight recorders), beside n4; jobs noted for 8 s of lap 1
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | eight | 35.6 | 24.1 | 20.9 | 47.7 | 0 | 417 | 20.8 | 28.2 | making textures 49, buffers 37, handing lists over 1 |
| 2 | eight | 35.8 | 24.2 | 19.5 | 51.4 | 1 | 418 | 20.4 | 28.4 | making textures 20, buffers 17, pages 1 |
| 3 | eight | 35.2 | 24.6 | 20.6 | 48.5 | 0 | 419 | 20.8 | 28.3 | buffers 44, making textures 40, pages 2 |
- **eight** (as it is; 3 laps): fps 35.54, 1% 24.3, 0.1% 20.3, longest 49.2 (worst 51.4), >50 1, CPU 418 ms, card 20.65 + 7.65 ms

### 2026-12-27 02:08 local: what holds the frame: the main thread's chain of job batches; real calls judge larp-more-better's functions
- **Real calls replayed off the game** (20,000 of each function, written down in lap 2 of n3, middle of 60 rounds, title -> theirs): `1d7580` shader parameter 314 -> 177 ns (KEPT, `title_opt/borrowed.rs`); `5283bf0` 4,215 -> 4,239
  a call; `4e3c0e0` 43.9 -> 45.0; `4de98b0` 29.7 -> 31.6; `4e8f440` 13.1 -> 14.0: NOT taken. With made-up calls (theirs and mine) four of the five had looked 17-38 % quicker: judge by real calls only. Bench and test: `runners/lmb-bench`, commit 1b9220e0.
- **A busy second thread (n3 lap 1, processor counters + switches, `smt_cost.py`):** alone 0.894 instructions a cycle, beside a busy one 0.647 = 72 % of the speed; the core does 1.45 times the work. 42 % of the game's CPU time runs that way.
- **The title's own async compute (n4, `ddk5`, five recorders) against eight (n5), one after the other, quick build, single laps:** 29.4 against 35.5 fps, card work 19.0 against 20.7 ms, card pauses 15 against 7.7 ms, CPU 412 / 418 ms.
  The queue takes 1.7 ms off the card; three recorders less cost 6 fps. Async only with all eight kept (LMB `async_lend.rs`, 6,300 lines, lends a context to single passes).
- **Who waits for whom (trace cs3, 5-12 s, 29.4 ms a frame; `thread_day.py`, `wait_enders.py`, `wait_width.py`):** the title's main thread RUNS 1.35 ms a frame and sleeps 28.0, in some 16 waits one after the other, all but
  1.7 ms (render thread) ended by job workers. The render thread runs 5.1 ms, waits 16.9 for recorders, 3.5 for the main thread, 2.9 for the card (that older build; tonight about 0.5). So the two halves are near balance and the
  card is not what the next frame waits for.
- **In the waits `67b779` 5.4, `5df645/8c4ea0` 2.1, `5df5ab` 1.3, `390e097` 1.2, `a612ae` 1.0 ms never more than 8-9 of the 13 workers run** (0 % of the time 11 or more), while cores are free: the second group of five does
  not take from the first's queue unless awake. `LARP_JOBS_OWN=1` is made for that; on 12/26 it gave nothing, at 560 ms CPU a frame. Being measured again in direct drawing (407 ms): session n6.
- Chain by job (n5, `chain_total.py`): 16.1 ms of joins a turn, 12.0 of it jobs running, 4.0 in line; the longest `3d972b0` 0.8, `3d74de0` 0.6, `3d83310` 0.4, `3d75960` 0.3: flat.

### 2026-12-27 02:10 local: session n6, 3 laps in one start (written by session.py), setting ddk0, run 20261227T050704Z-39688ab7: our own loop for the title's job workers (LARP_JOBS_OWN=1): both groups take from both queues; lap 1 traced
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | own | 34.4 | 22.4 | 17.0 | 58.8 | 2 | 422 | 21.7 | 29.2 |  |
| 2 | own | 36.3 | 24.4 | 21.7 | 46.1 | 0 | 410 | 20.6 | 27.7 | making textures 39, buffers 37, pages 2 |
| 3 | own | 36.4 | 25.8 | 23.4 | 42.7 | 0 | 399 | 20.6 | 27.4 | making textures 16, buffers 14, handing lists over 0 |
- **own** (as it is; 3 laps): fps 35.72, 1% 24.2, 0.1% 20.7, longest 49.2 (worst 58.8), >50 2, CPU 410 ms, card 20.97 + 7.14 ms

### 2026-12-27 02:26 local: session n7, 2 laps in one start (written by session.py), setting ddk0, run 20261227T052347Z-724c91c9: does the card write into the frame data we now take for known (check on, slow by intent)
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | check | 37.2 | 24.5 | 22.8 | 43.9 | 0 | 403 | 20.7 | 27.2 | making textures 109, buffers 44, handing lists over 6 |
| 2 | check | 37.0 | 26.4 | 24.8 | 40.3 | 0 | 402 | 20.7 | 27.1 | buffers 14, making textures 12, handing lists over 0 |
- **check** (as it is; 2 laps): fps 37.11, 1% 25.4, 0.1% 23.8, longest 42.1 (worst 43.9), >50 0, CPU 402 ms, card 20.71 + 6.42 ms

### 2026-12-27 02:41 local: session n8, 9 laps in one start (written by session.py), setting ddk0, run 20261227T053141Z-16551102: the frames' data: only what is new, with three helpers / without / all of it as before
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | old | 36.8 | 23.8 | 21.4 | 46.8 | 0 | 408 | 20.8 | 27.5 | making textures 26, buffers 17, making what is drawn into 9 |
| 2 | new | 37.7 | 26.8 | 24.4 | 41.0 | 0 | 384 | 20.6 | 26.6 |  |
| 3 | new+3 | 38.0 | 27.3 | 25.8 | 38.8 | 0 | 384 | 20.8 | 26.2 |  |
| 4 | new+3 | 36.9 | 23.7 | 21.9 | 45.6 | 0 | 394 | 20.8 | 27.4 |  |
| 5 | new | 37.9 | 26.7 | 24.6 | 40.7 | 0 | 394 | 20.7 | 26.5 | buffers 27, making textures 21, pages 1 |
| 6 | old | 37.1 | 25.4 | 22.1 | 45.3 | 0 | 404 | 20.7 | 27.3 | buffers 20, making textures 20, handing lists over 0 |
| 7 | old | 36.7 | 26.2 | 24.8 | 40.3 | 0 | 406 | 20.5 | 27.3 |  |
| 8 | new | 38.0 | 25.7 | 22.7 | 44.1 | 0 | 383 | 20.5 | 26.5 |  |
| 9 | new+3 | 37.6 | 27.1 | 25.4 | 39.4 | 0 | 394 | 20.5 | 26.7 |  |
- **old** (LARP_PC_KNOWN_FRAMES=0, LARP_PC_FRAME_HELPERS=0; 3 laps): fps 36.86, 1% 25.1, 0.1% 22.7, longest 44.1 (worst 46.8), >50 0, CPU 406 ms, card 20.68 + 6.69 ms
- **new** (LARP_PC_FRAME_HELPERS=0; 3 laps): fps 37.83, 1% 26.4, 0.1% 23.9, longest 41.9 (worst 44.1), >50 0, CPU 387 ms, card 20.58 + 5.96 ms
- **new+3** (as it is; 3 laps): fps 37.50, 1% 26.0, 0.1% 24.4, longest 41.3 (worst 45.6), >50 0, CPU 391 ms, card 20.71 + 6.05 ms

### 2026-12-27 02:47 local: session n9, 2 laps in one start (written by session.py), setting ddk0, run 20261227T054511Z-543d6447: who sends buffers to the card, and how much of it is new (census on, slow by intent)
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | census | 33.4 | 23.8 | 21.2 | 47.1 | 0 | 425 | 20.4 | 30.0 |  |
| 2 | census | 33.7 | 25.3 | 20.1 | 49.9 | 0 | 413 | 20.4 | 30.2 | buffers 96, making textures 31, pages 1 |
- **census** (as it is; 2 laps): fps 33.58, 1% 24.5, 0.1% 20.7, longest 48.5 (worst 49.9), >50 0, CPU 419 ms, card 20.39 + 9.69 ms

### 2026-12-27 02:54 local: session n10, 2 laps in one start (written by session.py), setting ddk0, run 20261227T055149Z-146a1100: does the card have what we take it to have, buffers too (check on)
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | check | 35.2 | 23.5 | 21.3 | 47.0 | 0 | 416 | 20.7 | 28.6 | buffers 20, making textures 10, pages 1 |
| 2 | check | 37.5 | 26.4 | 23.6 | 42.4 | 0 | 394 | 20.5 | 26.6 | buffers 22, making textures 19, handing lists over 1 |
- **check** (as it is; 2 laps): fps 36.35, 1% 24.9, 0.1% 22.4, longest 44.7 (worst 47.0), >50 0, CPU 405 ms, card 20.58 + 7.03 ms

### 2026-12-27 03:03 local: session n11, 8 laps in one start (written by session.py), setting ddk0, run 20261227T055430Z-ec6a81d8: buffers that are written again: only the new bytes / all of them
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | all | 37.7 | 26.3 | 23.1 | 43.3 | 0 | 394 | 20.9 | 26.9 | making textures 7, buffers 5, memory from Windows 2 |
| 2 | new | 38.5 | 26.9 | 20.8 | 48.0 | 0 | 384 | 20.8 | 26.1 |  |
| 3 | new | 37.8 | 27.6 | 25.3 | 39.5 | 0 | 396 | 20.8 | 26.5 |  |
| 4 | all | 37.4 | 26.8 | 22.9 | 43.7 | 0 | 397 | 20.7 | 27.0 | buffers 12, making textures 10, handing lists over 1 |
| 5 | all | 37.9 | 25.8 | 22.6 | 44.2 | 0 | 388 | 20.6 | 26.7 | buffers 11, making textures 9, pages 1 |
| 6 | new | 38.4 | 29.4 | 27.9 | 35.9 | 0 | 390 | 20.7 | 26.1 | making textures 20, buffers 17, handing lists over 0 |
| 7 | new | 38.0 | 26.8 | 24.2 | 41.3 | 0 | 386 | 20.8 | 26.2 | buffers 17, making textures 11, handing lists over 1 |
| 8 | all | 37.9 | 27.6 | 25.6 | 39.1 | 0 | 392 | 20.4 | 26.7 |  |
- **all** (LARP_PC_KNOWN_BUFFERS=0; 4 laps): fps 37.72, 1% 26.6, 0.1% 23.5, longest 42.6 (worst 44.2), >50 0, CPU 393 ms, card 20.66 + 6.16 ms
- **new** (as it is; 4 laps): fps 38.17, 1% 27.7, 0.1% 24.6, longest 41.2 (worst 48.0), >50 0, CPU 389 ms, card 20.77 + 5.47 ms

### 2026-12-27 03:07 local: session n12, 2 laps in one start (written by session.py), setting ddk0, run 20261227T060439Z-0a4d8d83: does the card write into the frames' data (looks twice), and the textures' sum by marks
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | check | 37.7 | 24.4 | 13.5 | 73.8 | 2 | 380 | 20.7 | 26.9 | buffers 8, making textures 1, pages 0 |
| 2 | check | 37.3 | 27.8 | 26.2 | 38.2 | 0 | 391 | 20.6 | 26.9 |  |
- **check** (as it is; 2 laps): fps 37.48, 1% 26.1, 0.1% 19.9, longest 56.0 (worst 73.8), >50 2, CPU 386 ms, card 20.64 + 6.26 ms

## 2026-12-27 03:15 - The wait chain taken apart; two copies of ours sent the same bytes again every frame (quick builds, v7/092, commits f5a106c5 to cfb42066)

**What the longest job of the chain was.** `turn_plan.py`: job `2678250` alone for 4.4 ms of a 24 ms turn. It is OUR `frame_done`: the frames' data on its way to the card. The job kept marks since 12/26 so that only new bytes go,
but it never once worked in the game: the engine makes ONE writable view of the whole block (0xdc00000 bytes, `u0.185`, seven compute programs), so everything counted as "the card may write there" (log: `102400 KiB the card may write itself`,
`4963 MiB, 4939 of them new`). That line had stood in every log.
- The view of the whole block is not taken at its word any more. New bytes 17 -> 5.2 MB a frame. `LARP_PC_KNOWN_FRAMES=0` (live) is the old way.
- Marks are now of what was sent (taken once into a buffer, 8 KB at a time); before, a write between mark and copy could have left old bytes on the card. Test `what_is_known_is_what_was_sent` fails with the old way in its second round.
- Three helper threads: 3.7 -> 1.55 ms, and not one more fps: nobody waits for that job (3% of the main thread's waits end with it). Off by default (`LARP_PC_FRAME_HELPERS`).
- **n8, 9 laps:** old 36.9 fps, 1% 25.1, CPU 406 ms, card 20.7 + 6.7 ms; new 37.8, 26.4, 387 ms, 20.6 + 6.0. (The old way was dearer in this build than before, 6.5 instead of 4.3 ms, for it also took everything twice: part of the difference.)

**The same with buffers.** Census n9 (`LARP_PC_SENT_CENSUS=1`): 23.5 MiB of buffers a frame are copied at the engine's unlocks, 2.0 new, 2.8 for the first time, **18.7 on the card already**: the engine never says which part it wrote ("0 of a part").
- `Space::write_new`: known is a piece whose 64 KiB nobody else wrote since, whose memory is the same, and where the card was never told to write. `LARP_PC_KNOWN_BUFFERS=0` (live) is the old way.
- **n11, 8 laps:** all 37.7 fps, 1% 26.6, 0.1% 23.5, CPU 393 ms, card 20.7 + 6.2; new 38.2, 27.7, 24.6, 389 ms, 20.8 + 5.5.
- **Safe?** `LARP_PC_KNOWN_CHECK=1` reads the card's memory back: n10/n12 1.26 million pieces of buffers, 0 others; n12 2.3 million of the frames' data, 0 others. (n7 and n10 had shown 17 and 35: the check looked while a job was at it. It looks twice now.)
- The sum over textures the title writes itself (187, 20 writes a frame) by marks instead of word by word: it was 6.0 ms a frame in trace n6. Not measured by itself.

**The chain itself** (`late_jobs.py`, `job_path.py`, `hops.py`, log n5): the main thread's long waits are chains of about 50 small jobs one after another, flat: no job has more than 0.3 ms of a wait. 5,528 jobs a frame; from one to the next on a worker 0.23 us
(1.3 ms a frame over all threads): handing over is not the cost. So the chain gets shorter only as the jobs get quicker, and those wait for memory (title: 0.73 instructions a cycle, 6.1 misses per 1,000). Less traffic of ours helps all of them:
the 19 ms of n8 are far more than the 3 ms the job itself got shorter (n3: memcpy 12.4 ms a frame with 22 misses per 1,000).
- `96f50` (visibility, 6.0 ms own): 1.4 instructions a cycle, 0.1 misses: already good code. Single loop `a5a6a` 0.7 ms.
- **n6 (`LARP_JOBS_OWN=1`):** 36.3/36.4 against 35.8/35.2 fps, within scatter. Stays off until a longer session.
- **Second threads:** a thread beside a busy one runs at 72%, the core does 1.45 times the work; no ready thread waits. No gain there.

**Tried before, do not repeat:** reading the store of unpacked data past Windows' cache (V7-DIRECT-IDEAS.md, 12/26 12:35).
**Next, by size:** 11,000 small copies a frame ("the engine is done with"), 2.3-2.8 ms, three quarters of it fences: many may come before the frame's own job, which sends them again; the wary 13.7 MB of the frames' data that go every time (2.4 MB a frame);
sound decoding 10.8 ms; the recorders 120 ms (judge in a full build: the quick one does not inline).
**Test state:** two of the renderer's tests fail and did not come from this: `the_quad_masks_program_is_its_sources...` and `an_interface_for_an_ordinary_screen...` (519 instead of 520); their files are untouched. Not looked into.
**Saves:** the laps save on their own (v268 -> v391 of the player's file tonight). Copies from before: `@WORK@/old\saves-before-n2` (before tonight's laps), `saves-before-n7`.

### 2026-12-27 03:32 local: laps dh (written by laps.py): full build of tonight's batch (only new bytes go to the card) against the play build v7tq, one sweep
| lap | setting | fps | 1% | 0.1% | longest | >50 | CPU ms | CPU W | load | busiest | GPU W | card works | with gaps | in the long frames (ms, all threads) | run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | dh0 | 38.9 | 26.9 | 23.0 | 43.4 | 0 | 362 | 97 | 47% | 76% | 126 | 21.0 | 25.5 | asleep until the card was so far 60, making textures 51, buffers 36 | 1f771bdd |
| 2 | ta1 | 37.7 | 26.1 | 21.8 | 45.8 | 0 | 471 | 102 | 55% | 78% | 125 | 0.0 | 0.0 |  | 544709c6 |
| 3 | ta1 | 38.0 | 26.3 | 20.3 | 49.2 | 0 | 458 | 102 | 56% | 78% | 126 | 0.0 | 0.0 |  | 64e8611b |
| 4 | dh0 | 39.0 | 28.5 | 22.9 | 43.6 | 0 | 355 | 96 | 44% | 74% | 127 | 21.5 | 25.4 | asleep until the card was so far 110, making textures 77, buffers 59 | ece5bcd7 |
| 5 | dh0 | 39.2 | 27.7 | 21.7 | 46.2 | 0 | 359 | 97 | 46% | 75% | 125 | 20.9 | 25.4 | asleep until the card was so far 82, making textures 25, buffers 20 | 0a8cb896 |
| 6 | ta1 | 37.5 | 25.6 | 16.1 | 62.0 | 1 | 473 | 102 | 55% | 77% | 124 | 0.0 | 0.0 |  | 42cd53eb |
- **dh0** (3): fps 39.0, 1% 27.7, 0.1% 22.5, longest 44.4 (worst 46.2), CPU 359 ms, card 21.14 + 4.29 ms
- **ta1** (3): fps 37.7, 1% 26.0, 0.1% 19.4, longest 52.3 (worst 62.0), CPU 467 ms, card 0.00 + 0.00 ms

### 2026-12-27 03:37 local: session n13, 2 laps in one start (written by session.py), setting ddk0, run 20261227T063439Z-55222f42: small copies before and after the frame's count, who says the card writes (census on, slow by intent)
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | census | 36.1 | 23.9 | 22.1 | 45.3 | 0 | 401 | 20.5 | 28.2 | buffers 18, handing lists over 1, making textures 1 |
| 2 | census | 37.2 | 28.3 | 23.1 | 43.3 | 0 | 376 | 20.3 | 27.0 |  |
- **census** (as it is; 2 laps): fps 36.63, 1% 26.1, 0.1% 22.6, longest 44.3 (worst 45.3), >50 0, CPU 388 ms, card 20.44 + 7.16 ms

### 2026-12-27 03:43 local: session n14, 6 laps in one start (written by session.py), setting ddk0, run 20261227T063721Z-6547807b: views made once and copied / made twice as before
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | twice | 38.1 | 26.6 | 22.5 | 44.5 | 0 | 390 | 21.0 | 26.2 | buffers 23, making textures 12, pages 0 |
| 2 | once | 38.6 | 27.8 | 22.6 | 44.3 | 0 | 380 | 20.8 | 26.1 |  |
| 3 | once | 38.4 | 27.3 | 25.1 | 39.8 | 0 | 377 | 20.8 | 26.3 |  |
| 4 | twice | 37.8 | 27.1 | 25.7 | 38.8 | 0 | 388 | 20.7 | 26.5 |  |
| 5 | twice | 38.3 | 26.1 | 22.0 | 45.5 | 0 | 371 | 20.8 | 26.0 | buffers 15, making textures 13, pages 0 |
| 6 | once | 38.0 | 26.3 | 23.4 | 42.7 | 0 | 383 | 20.8 | 26.6 | making textures 40, buffers 39, pages 2 |
- **twice** (LARP_PC_VIEWS_TWICE=1; 3 laps): fps 38.05, 1% 26.6, 0.1% 23.4, longest 42.9 (worst 45.5), >50 0, CPU 383 ms, card 20.82 + 5.42 ms
- **once** (as it is; 3 laps): fps 38.34, 1% 27.1, 0.1% 23.7, longest 42.3 (worst 44.3), >50 0, CPU 380 ms, card 20.80 + 5.53 ms

### 2026-12-27 03:47 local: session n15, 2 laps in one start (written by session.py), setting dh0, run 20261227T064453Z-c3d8c786: full build v7dh, traced: where its time goes
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | full | 37.6 | 27.5 | 24.5 | 40.8 | 0 | 372 | 22.5 | 26.9 |  |
| 2 | full | 39.3 | 29.1 | 23.8 | 42.0 | 0 | 363 | 21.0 | 25.5 |  |
- **full** (as it is; 2 laps): fps 38.49, 1% 28.3, 0.1% 24.2, longest 41.4 (worst 42.0), >50 0, CPU 367 ms, card 21.76 + 4.43 ms

## 2026-12-27 04:00 - First sweep in which direct drawing beats the play build on every number (full builds, no PGO)

- **`bin\larp-134-v7dh.exe` C9F772F5** (commit cfb42066; fat LTO, one unit, native, no PGO; 14 min, 0 WHEA; symbols `xperf\pdb-v7dh-C9F772F5`). Sweep `dh`, 6 laps, fast-drive-short, 2.30 GHz, dh0 ta1 ta1 dh0 dh0 ta1:
  - **dh0 (direct): 39.0 fps, 1% 27.7, 0.1% 22.5, longest 44.4 (worst 46.2), over 50 ms: 0, CPU 359 ms, card 21.1 + 4.3 ms**
  - ta1 (play build v7tq): 37.7 fps, 1% 26.0, 0.1% 19.4, longest 52.3 (worst 62.0), CPU 467 ms
  - The goal (40+, 28+, 24+, 340 ms, 25 ms, none over 50) is NOT met: 1.0 fps, 0.3, 1.5, 19 ms and 0.4 ms are missing. Pictures by night, day and in motion are not compared yet, and nothing was looked at in 4K.
- **n14, views (b215ac5b), 6 laps:** every view had been made twice, once for each of our two heaps: 38.05 -> 38.34 fps, CPU 383 -> 380 ms (within scatter; trace n6 promised 1.5-2 ms). In the same commit: a texture's size is asked once for each shape (1.0 ms a frame).
- **Census n13, two questions closed:** the 11,000-16,000 small copies a frame are NOT needless (all lie in the part of the heaps taken from above, which the frame's job does not cover); the 13.7 MB the card "may write" are real writable views of the engine's
  (`views.rs`, 399 pieces of 64 KiB). Both stay.
- **Fewer barriers for those small copies: DROPPED.** Two in place of four: 215-230 -> 212-223 ns each on write-combined memory, 1 and 8 threads. The flush of the card's line is the cost. Do not repeat.
- **Trace n15 (full build v7dh, 39.3 fps):** `Recorder::arguments` 36 ms a frame over the eight recorders (`stage` 10.6 own, `cell` 9.1, `slot_of` 7.3, `look_up` 5.2), no line above 1.6 ms. Largest piece of translation left; to be worked on with `recbench.sh`.
  Then: `ExecuteIndirect` 6 ms (the driver's), sound decoding 10.2 ms, layouts 3.8 ms. `files::sum` (6 ms in n6) is gone.
- New tools: `callers_of.py` (who brings a module's time about), `above.py` (callers above a function), `drv.py` (driver time by our function), `ours_flat.py`, `hot_in.py` (hottest addresses of a title function), `late_jobs.py`, `hops.py`, `put_v7k.sh` (quick build to its place).
- Running from 03:59: full build v7di of b215ac5b, then sweep `di` (di0; di1 with `LARP_JOBS_OWN=1`; ta1).
So those laps did not write them, and the entry of 03:15 is wrong to blame the laps for v268 -> v391. What changed them between
  the copies `saves-before-n2` and `saves-before-n7` is not known.

### 2026-12-27 04:04 local: session q1, 2 laps in one start (written by session.py), setting di4, run 20261227T070208Z-0391cad8: 4K out, 1080p inside: baseline, traced, one frame listed
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | base | 30.5 | 23.9 | 22.7 | 44.0 | 0 | 387 | 30.1 | 32.8 |  |
| 2 | base | 31.6 | 16.8 | 3.0 | 330.7 | 2 | 370 | 29.0 | 31.6 | asleep until the card was so far 40, buffers 11, memory from Windows 8 |
- **base** (as it is; 2 laps): fps 31.06, 1% 20.4, 0.1% 12.9, longest 187.4 (worst 330.7), >50 2, CPU 379 ms, card 29.52 + 2.69 ms

### 2026-12-27 04:35 local: NEW GOAL, tests at 4K output / 1080p inside; gaps; a draw's fixed cost; one device loss
- **Baseline q1** (full build v7di 4BE363AA, setting `di4`, 2 laps in one start, lap 1 traced, a frame listed in lap 2; 2.30 GHz): lap 1 30.5 fps, 1% 23.9, 0.1% 22.7, longest 44.0, CPU 387 ms, card 30.1 of 32.8 ms. (Lap 2: 31.6 fps; its 331 ms frame is the listing.)
- **Gaps at 4K (trace q1):** the main queue works 96.3% of the time. The processor is never late (0.00 ms a frame; at 1440p 0.72). What is left is 1.24 ms a frame waiting for the structures for rays on the queue beside. So at 4K the card is the limit.
- **Slow against fast stretches of the lap** (31.0 against 26.7 ms of work): the draws into six targets +1.97 ms (5.4 -> 7.3), structures +0.5, shadow depth +0.4.
- **The geometry pass is not held up by pixels:** 1.18 shaded pixels for each of the screen. 5,077 draws, 4,165 of them with numbers the card reads itself, 1,655 with none at all.
- **What a draw costs an RX 6800 before it draws** (`draws_cost.rs`, off the game): mesh draw told directly 37 ns; **mesh draw whose numbers the card reads 603 ns, empty 587**; dispatch the same way 86, vertices 127; a change of pipeline ~500, six roots ~140. Neither the layout of the numbers nor their memory matters; 8 in one call 146 each, 64 in one 89.
  A frame has 6,442 such mesh draws = ~3.6 ms. Other ways: amplification programs and calls that set roots HANG this driver (do not try again); asking first (predication) saves 0.9 ms at best.
- **Next: joined draws.** Neighbours with one pipeline become one call: 6,419 draws are 1,789 runs, in 3,666 of them only the mesh program's own values change; eight mesh programs have 59% of them. ~2 ms a frame, and the processor sets nothing for those draws.
- **Lists split in front of the first rays** (d245a2f5, meant to take the 1.24 ms): session q2 (quick build, setting `dq4`) **lost the device in lap 1**, 38 s into the world, with the split on. Before it the bench had hung the card four times (driver restarted each time), so it may be either. OFF by default now; the listing says from now on what the builds read, to check it without a run.

### 2026-12-27 05:09 local: session q4, 6 laps in one start (written by session.py), setting dq4, run 20261227T080305Z-d27a12b4: 4K: neighbouring mesh draws in one call (joined) against each by itself (apart)
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | apart | 30.4 | 23.7 | 21.6 | 46.3 | 0 | 417 | 30.0 | 33.0 |  |
| 2 | joined | 32.0 | 27.0 | 24.6 | 40.6 | 0 | 406 | 28.8 | 31.4 |  |
| 3 | joined | 31.7 | 26.4 | 24.3 | 41.1 | 0 | 408 | 28.8 | 31.5 |  |
| 4 | apart | 31.4 | 25.6 | 21.0 | 47.7 | 0 | 428 | 28.7 | 31.7 |  |
| 5 | apart | 31.5 | 25.2 | 22.3 | 44.8 | 0 | 427 | 28.9 | 31.8 |  |
| 6 | joined | 32.1 | 27.4 | 26.3 | 38.1 | 0 | 398 | 28.4 | 31.1 |  |
- **apart** (LARP_PC_RUNS=0; 3 laps): fps 31.11, 1% 24.8, 0.1% 21.6, longest 46.3 (worst 47.7), >50 0, CPU 424 ms, card 29.19 + 3.00 ms
- **joined** (LARP_PC_RUNS=1; 3 laps): fps 31.92, 1% 26.9, 0.1% 25.1, longest 39.9 (worst 41.1), >50 0, CPU 404 ms, card 28.68 + 2.67 ms

### 2026-12-27 05:22 local: session q5, 6 laps in one start (written by session.py), setting dq4, run 20261227T081535Z-d95158f5: 4K: all mesh draws in joined calls (joined) against each by itself (apart)
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | joined | 30.6 | 24.3 | 22.7 | 44.1 | 0 | 424 | 30.0 | 32.9 |  |
| 2 | apart | 31.6 | 27.0 | 26.2 | 38.2 | 0 | 401 | 28.9 | 31.5 |  |
| 3 | apart | 31.7 | 26.2 | 24.9 | 40.2 | 0 | 405 | 28.9 | 31.5 |  |
| 4 | joined | 31.9 | 25.7 | 23.3 | 42.8 | 0 | 412 | 28.6 | 31.3 |  |
| 5 | joined | 31.9 | 26.7 | 25.4 | 39.4 | 0 | 406 | 28.4 | 31.2 |  |
| 6 | apart | 31.7 | 27.2 | 24.0 | 41.7 | 0 | 408 | 29.1 | 31.7 |  |
- **joined** (LARP_PC_RUNS=1; 3 laps): fps 31.44, 1% 25.6, 0.1% 23.8, longest 42.1 (worst 44.1), >50 0, CPU 414 ms, card 29.02 + 2.79 ms
- **apart** (LARP_PC_RUNS=0; 3 laps): fps 31.70, 1% 26.8, 0.1% 25.0, longest 40.0 (worst 41.7), >50 0, CPU 405 ms, card 28.96 + 2.61 ms

## 2026-12-27 05:45 - Joined mesh draws in the game, the big jobs ranked, copies (quick builds of v7/092, commits 954c1e48 and after)

**Test method, two mistakes found (they touch older sessions too):**
- A live switch that stood in the file from the start was lost if the renderer had not asked for it yet (`live.rs`). So lap 1 of EVERY session ran as the environment says, whatever its label: n8 lap 1 "old" was new, q4 lap 1 "apart" was joined, and so on. Fixed.
- The first lap of a start is about 1 fps slower whatever it runs. With 6 laps it sits on one side of the averages: q4 said joined +0.8 fps, q5 said -0.3. `session.py` now flies one lap to warm up and does not count it (4 laps or more).
- `session.py` stops the game for good when it fails (q6 flew on for 7 minutes), and gives a start 180 s.

**Joined mesh draws (q4 + q5 without their first laps, 5 laps each; two thirds of the joined programs were still refused):** apart 31.6 fps, 1% 26.2, 0.1% 23.7, CPU 414 ms, card 28.9 ms; joined 31.9, 26.6, 24.8, 406, 28.6.
- The estimate of 3,666 joinable draws a frame was WRONG: `why_split.py` on the listed frame: of 4,151 neighbours with the same programs the PIXEL program reads other constants for 2,773 (`b2.0`). 1,246 are the same for it, and some 800 have no pixel program.
- 1,207 of those 1,246 would still have ended the run, because a table is written anew for an entry only the mesh program reads. `ps_reads.py` lists what each pixel program reads of its tables (2 of 8,541 cannot be told); the words stay while none of that changes.
- Forms: 6,708 of 6,761 mesh programs (66 of them the pack's own for single pixel programs, half of all draws). 4,303 had been refused by D3D12 because their size was rounded up; test `every_pair_has_a_twin_the_driver_takes` tells such things off the game.
- Raw views of 4 GiB take the device away: windows are below 2 GiB.

**The big jobs (`big_jobs.py`, jobs-n5, 1440p):** the main thread waits 16.1 ms a turn; jobs long in one piece (>= 200 us) are 4.3 ms of that.
- `2678250` (ours, 4.4 ms before e9c388bf): 0.06 ms of the chain. Nobody waited for it; the gain of e9c388bf came from less traffic.
- `3d972b0` 0.81 ms: 13 runs of 0.84 ms = all 13 job workers, in five pieces a worker, dealt out as they come. As wide as it gets.
- `3d74de0` 0.62 (11 runs), `395d4f0` 0.26 (8 runs), `4200`, `2734c40`: loops already.
- `3d83310` 0.38 ms: the one real single piece (`4eaf250`: bounds of changed objects, one after another; then it puts them into a shared tree). About 0.35 ms to win, with a risk of races. Not touched.
- `3d75960` 0.33, `1031990` 0.21, `c63090` 0.20, `29ecec0` 0.16: singles below 0.35 ms each.

**Does the card wait for the CPU at 4K?** q5 trace: 0.02 ms a frame. (1440p, n15: 0.72 ms.) So nothing of this is an fps at 4K today; at 1440p at most 2%.

**Copies:** copy queue 2.96 ms a frame at 4K, 28 packets, 11-19 MB a frame (overlay): 4-6 GB/s, below what the bus can do. The main queue does not wait for it (all of its 1.28 ms are ray structures). n8: the card's own work stayed the same with the
data gone (20.7 -> 20.6 ms), the pauses shrank (6.7 -> 6.0): copies cost by being waited for, not by slowing the shaders.

### 2026-12-27 05:46 local: session q7, 7 laps in one start, the first to warm up, not in the averages (written by session.py), setting dq4, run 20261227T083829Z-1efae502: 4K: mesh draws in joined calls, all pipelines accepted now (joined) against each by itself (apart)
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | apart | 31.6 | 24.2 | 16.5 | 60.4 | 2 | 405 | 28.7 | 31.5 |  |
| 2 | apart | 31.6 | 26.7 | 25.6 | 39.1 | 0 | 403 | 29.1 | 31.7 |  |
| 3 | joined | 32.1 | 27.2 | 24.3 | 41.1 | 0 | 397 | 28.5 | 31.1 |  |
| 4 | joined | 31.9 | 25.9 | 23.8 | 42.1 | 0 | 401 | 28.4 | 31.3 |  |
| 5 | apart | 31.8 | 26.4 | 25.1 | 39.8 | 0 | 400 | 29.0 | 31.6 |  |
| 6 | apart | 31.6 | 27.0 | 25.3 | 39.6 | 0 | 398 | 28.8 | 31.5 |  |
| 7 | joined | 32.3 | 27.2 | 24.5 | 40.9 | 0 | 398 | 28.2 | 30.9 |  |
- **apart** (LARP_PC_RUNS=0; 3 laps): fps 31.70, 1% 26.7, 0.1% 25.3, longest 39.5 (worst 39.8), >50 0, CPU 400 ms, card 28.98 + 2.60 ms
- **joined** (LARP_PC_RUNS=1; 3 laps): fps 32.11, 1% 26.8, 0.1% 24.2, longest 41.3 (worst 42.1), >50 0, CPU 399 ms, card 28.39 + 2.74 ms

**q7, the clean one (7 laps, first not counted, 6,708 forms, labels right):** apart 31.7 fps, 1% 26.7, 0.1% 25.3, CPU 400 ms, card 28.98 + 2.60 ms; joined 32.1, 26.8, 24.2, 399, 28.39 + 2.74. So +0.4 fps and -0.6 ms of the card's work; 1% the same,
0.1% 1.1 lower (three laps, inside their spread; to be watched). No device lost in q4, q5, q7 (ray split off). Pictures q4: nothing broken seen; day, motion and a full build still to come.
**What ends the runs (q6 log, 74 million draws, 1.32 a call):** other views or addresses for the pixel program 56%, another signature 16%, another pipeline 9%, a table's words 9%, fixed state 5%, targets 5%.
**Next for this:** the pixel program's own constants (`b2.0`) in the row too, with the draw's number handed on by the mesh program: up to 2,773 calls more a frame, about 1.5 ms at the bench's price, less what the pixel program pays for reading them from a buffer. Bench first.

### 2026-12-27 05:50 local: session q8, 2 laps in one start (written by session.py), setting dq4, run 20261227T084806Z-d0c82312: one frame written down with what the structures' builds read
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | asis | 31.9 | 25.5 | 23.0 | 43.4 | 0 | 416 | 28.3 | 31.3 |  |
| 2 | asis | 31.7 | 15.8 | 2.6 | 379.6 | 2 | 404 | 28.8 | 31.6 | asleep until the card was so far 22, buffers 17, making textures 13 |
- **asis** (LARP_PC_RAYS_SPLIT=0; 2 laps): fps 31.81, 1% 20.7, 0.1% 12.8, longest 211.5 (worst 379.6), >50 2, CPU 410 ms, card 28.56 + 2.91 ms

### 2026-12-27 06:02 local: session q9, 7 laps in one start, the first to warm up, not in the averages (written by session.py), setting dq4, run 20261227T085516Z-c3893381: 4K: lists end in front of their first rays (split) or not (one), instances kept for the builds in both
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | split | 30.5 | 24.1 | 22.5 | 44.4 | 0 | 405 | 29.9 | 32.9 |  |
| 2 | split | 31.9 | 26.8 | 23.2 | 43.1 | 0 | 390 | 28.8 | 31.5 |  |
| 3 | one | 31.9 | 27.5 | 25.4 | 39.4 | 0 | 392 | 28.6 | 31.4 |  |
| 4 | one | 31.9 | 26.9 | 26.0 | 38.5 | 0 | 398 | 28.5 | 31.3 |  |
| 5 | split | 31.9 | 27.3 | 26.0 | 38.5 | 0 | 403 | 28.8 | 31.5 |  |
| 6 | split | 31.8 | 26.3 | 24.6 | 40.7 | 0 | 405 | 28.8 | 31.5 |  |
| 7 | one | 32.0 | 27.1 | 25.2 | 39.7 | 0 | 397 | 28.3 | 31.0 |  |
- **split** (LARP_PC_RAYS_SPLIT=1; 3 laps): fps 31.85, 1% 26.8, 0.1% 24.6, longest 40.8 (worst 43.1), >50 0, CPU 399 ms, card 28.77 + 2.75 ms
- **one** (LARP_PC_RAYS_SPLIT=0; 3 laps): fps 31.92, 1% 27.2, 0.1% 25.5, longest 39.2 (worst 39.7), >50 0, CPU 396 ms, card 28.47 + 2.78 ms

### 2026-12-27 06:17 local: session q10, 10 laps in one start, the first to warm up, not in the averages (written by session.py), setting dq4, run 20261227T090642Z-f8fd1ac7: 4K: the graphics queue draws on beside the structures' builds (ahead), also in the list with the first rays (both), or stands still for them (before)
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | both | 31.6 | 25.2 | 24.4 | 40.9 | 0 | 423 | 29.9 | 31.8 |  |
| 2 | both | 32.9 | 27.7 | 26.3 | 38.1 | 0 | 410 | 28.9 | 30.6 |  |
| 3 | ahead | 32.6 | 27.9 | 25.9 | 38.5 | 0 | 406 | 28.7 | 30.7 |  |
| 4 | before | 31.9 | 26.1 | 24.6 | 40.6 | 0 | 407 | 28.7 | 31.5 |  |
| 5 | before | 32.0 | 27.4 | 25.2 | 39.6 | 0 | 406 | 28.5 | 31.2 |  |
| 6 | ahead | 32.4 | 25.8 | 24.7 | 40.6 | 0 | 402 | 28.8 | 31.0 |  |
| 7 | both | 32.9 | 26.2 | 23.9 | 41.9 | 0 | 393 | 28.6 | 30.4 |  |
| 8 | both | 32.8 | 24.1 | 18.2 | 55.0 | 1 | 414 | 28.6 | 30.6 | making textures 15, buffers 10, memory from Windows 1 |
| 9 | ahead | 32.5 | 25.3 | 23.9 | 41.9 | 0 | 407 | 28.3 | 30.8 |  |
| 10 | before | 32.1 | 26.9 | 24.5 | 40.8 | 0 | 414 | 28.3 | 31.1 |  |
- **both** (LARP_PC_RAYS_AHEAD=1, LARP_PC_RAYS_SPLIT=1; 3 laps): fps 32.85, 1% 26.0, 0.1% 22.8, longest 45.0 (worst 55.0), >50 1, CPU 406 ms, card 28.70 + 1.84 ms
- **ahead** (LARP_PC_RAYS_AHEAD=1, LARP_PC_RAYS_SPLIT=0; 3 laps): fps 32.51, 1% 26.3, 0.1% 24.8, longest 40.3 (worst 41.9), >50 0, CPU 405 ms, card 28.59 + 2.23 ms
- **before** (LARP_PC_RAYS_AHEAD=0, LARP_PC_RAYS_SPLIT=0; 3 laps): fps 31.99, 1% 26.8, 0.1% 24.8, longest 40.3 (worst 40.8), >50 0, CPU 409 ms, card 28.50 + 2.78 ms

## 2026-12-27 06:30 - The wait for ray structures: 1.3-1.5 -> 0.6 ms a frame, and a real fault behind it (quick builds, 4K)

**The fault, in every direct build since 0f0074ae (not in the play build v7tq, which does not use that renderer):** the engine writes over its list of instances right behind the build that reads it (`969c1cef8b783b39`, `CS_InstanceRotationFixup`: a packed
rotation in place of each instance's). The builds go to a queue beside the graphics queue, which did not wait there: they read 5,187 instances half or all written over. Found by `rays_beside.py` on a frame written down with what the builds read (q8).
The graphics queue copies the list first now (0.45 MB). Test `instances_are_built_as_they_were_when_the_engine_asked` holds the other queue back as long as can be: without the copy the ray hits nothing.
Likely what lost the device in q2; not proven. Whether reflections looked wrong for it: to be looked at in pictures.

**Why the main queue stood still:** not in front of the first rays, as I had it, but at the END OF THE BATCH: `signal()` had it wait for what is built beside it, for memory may be given back then. The first batch ends right behind the builds, so nothing ran beside them
(`frame_line.py`), with 2,148 things ready. Now the ENGINE is told later (when both are through), and the queue goes on. `LARP_PC_RAYS_AHEAD=0` (live): as before. If eight batches end without rays it waits after all.
- **q9 (split alone):** 31.9 / 31.9 fps, wait 1.55 ms: no use by itself, for the wait was elsewhere.
- **q10, 9 laps:** before 32.0 fps, 1% 26.8, 0.1% 24.8, CPU 409 ms, card 28.50 + 2.78 ms; ahead 32.5, 26.3, 24.8, 405, 28.59 + 2.23; ahead and split 32.9, 26.0, 22.8, 406, 28.70 + 1.84. Main queue busy 98.2 %, standing 0.59 ms a frame.
- The 1% low did not gain. Lap 8 had one frame of 55 ms (making textures 15 ms, buffers 10 ms).
- No device lost in q9 and q10 (8 laps with the split). It is on by default again.

### 2026-12-27 06:40 - Bench, no game: a draw's pixel constants by row in joined draws: LOSES, not built
`join_ps.py` + `join_ps_try.py` (busiest pixel programs of q1's listing, both forms through rga for gfx1030, with a stand-in vertex program: rga takes no mesh programs with this driver). 13 of 16 compared, 3 refused by rga.
- Large materials: 14-24 vector memory reads more in each program, registers 27 -> 32, 37 -> 47, 37 -> 64, 38 -> 64, 148 -> 182. Constants come by scalar reads today; by row they may differ within a wave, so each lane reads its own.
- It would spare ~2,700 calls, ~1 ms of recording by estimate. At 4K the card waits for the processor 0.02 ms a frame: nothing to win there, and pixels to lose. Counts are of instructions, not times.
- Not tried: one loop per row around the whole program (scalar reads again).

### 2026-12-27 06:29 local: session q11, 3 laps in one start (written by session.py), setting dq4f, run 20261227T092531Z-54a5c838: 4K: times of each frame, to see what its slow ones are made of
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | usual | 32.7 | 25.8 | 22.8 | 43.8 | 0 | 406 | 28.7 | 30.6 |  |
| 2 | usual | 32.9 | 28.0 | 26.8 | 37.4 | 0 | 397 | 28.7 | 30.4 |  |
| 3 | usual | 33.0 | 26.7 | 24.4 | 41.0 | 0 | 393 | 28.6 | 30.3 |  |
- **usual** (LARP_PC_RAYS_AHEAD=1; 3 laps): fps 32.86, 1% 26.8, 0.1% 24.7, longest 40.7 (worst 43.8), >50 0, CPU 399 ms, card 28.65 + 1.79 ms

## 2026-12-27 07:10 - What the slow frames are made of (q11: 3 laps at 4K, quick build, 32.9 fps, 1% 26.8, 0.1% 24.7, CPU 399 ms, card 28.7 + 1.8 ms)
New: the card's times tell unpacking, triangle builds, instance builds and shrinking apart; the file of single frames says what was built (`LARP_PC_RENDER_TIMES_FILE`, setting `dq4f`). Scripts: `slow_frames.py` (trace), `slow_kinds.py`, `slow_fit.py`, `card_table.py`, `overdraw.py`.
(A line of that file can hold two frames' work: read three frames together, `slow_fit.py`. Traces: two presents a real frame, cut at the builds' queue.)
- **Slowest 5% of real frames in the traces:** builds 5.3-5.5 ms against 3.1-3.4; the main queue stood 4.1-4.3 ms in them before today's change (q5, q9), 1.8 after (q10).
- **Slowest 3% in q11:** 34.9 against 30.4 ms, graphics work +4.5 ms: triangle builds +0.74 (other queue), geometry pass +0.57, our own lists +0.33, one-target pass +0.27, irradiance shading +0.26, the rest in many small parts.
- **Price of builds:** ~14 us a thousand new triangles (fit explains 71%); a frame has 16 k new ones (median), 121 k (95%), 596 k (most: about 8 ms in one frame).
- **Flags are no lever** (bench `what_a_build_costs`, no game): 14.2 us a thousand as in the game; "fast build" = none; without shrinking 12-26% less, but more card memory. Not changed.
- Most new triangles are of structures the engine builds itself (~5,000 each), hardly any of its files'. Spreading them over frames would need copies of their triangles and could leave an object out of reflections for a frame: NOT built.
- **Geometry pass, 6.1 of 27.2 ms, the only large single item** (next: 1.7). In a written-down frame (q8) the picture is covered 1.52 times (q1: 1.25), so overdraw is small. 2,871 of 5,067 draws leave no pixel: 1,629 have no groups (the game culled them), 1,243 are worked through for nothing (609 k of 2.38 M triangles, 24% of the mesh threads). Those that show have under 2 pixels a triangle.
- Not known yet: whether that pass is held up by its geometry or by shading tiny triangles. (Not by `--pmc`, as first written here: those are the processor's counters.) Times of its stretches beside the card's own counts (pipeline statistics) will say it; then either leave hidden draws out by the last frame's depth, or lighten the pixel programs.

### 2026-12-27 06:39 local: session q12, 3 laps in one start (written by session.py), setting dq4f, run 20261227T093621Z-3d42f8ff: 4K: the card's counts beside the times of draws, to see what the geometry pass is held up by
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | usual | 32.3 | 25.8 | 19.7 | 50.8 | 1 | 418 | 29.0 | 30.9 |  |
| 2 | usual | 32.4 | 26.0 | 24.5 | 40.9 | 0 | 409 | 29.1 | 31.1 |  |
| 3 | usual | 32.5 | 27.0 | 25.5 | 39.2 | 0 | 406 | 29.0 | 30.8 |  |
- **usual** (LARP_PC_RAYS_AHEAD=1; 3 laps): fps 32.39, 1% 26.2, 0.1% 23.2, longest 43.6 (worst 50.8), >50 1, CPU 411 ms, card 29.02 + 1.93 ms

### 2026-12-27 06:55 local: session q13, 9 laps in one start, the first to warm up, not in the averages (written by session.py), setting dq4, run 20261227T094555Z-e88a952e: 4K: new structures that need nothing of the graphics queue are built at once (early) or behind it (behind)
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | early | 29.3 | 21.7 | 19.9 | 50.4 | 1 | 428 | 32.9 | 34.2 | asleep until the card was so far 17, handing the picture over 17, buffers 4 |
| 2 | early | 27.9 | 22.5 | 21.4 | 46.7 | 0 | 412 | 35.0 | 36.2 |  |
| 3 | behind | 33.0 | 27.7 | 25.9 | 38.6 | 0 | 399 | 28.6 | 30.4 |  |
| 4 | behind | 32.8 | 26.6 | 21.7 | 46.0 | 0 | 409 | 28.8 | 30.6 |  |
| 5 | early | 29.0 | 23.5 | 22.4 | 44.6 | 0 | 409 | 32.9 | 34.1 |  |
| 6 | early | 28.2 | 22.2 | 19.7 | 50.7 | 1 | 416 | 33.9 | 35.2 |  |
| 7 | behind | 32.7 | 24.8 | 22.1 | 45.3 | 0 | 403 | 28.7 | 30.8 |  |
| 8 | behind | 32.6 | 24.9 | 23.6 | 42.3 | 0 | 415 | 28.5 | 30.7 |  |
| 9 | early | 27.7 | 23.2 | 22.3 | 44.9 | 0 | 414 | 34.8 | 36.1 |  |
- **early** (LARP_PC_RAYS_EARLY=1; 4 laps): fps 28.21, 1% 22.9, 0.1% 21.5, longest 46.7 (worst 50.7), >50 1, CPU 413 ms, card 34.16 + 1.22 ms
- **behind** (LARP_PC_RAYS_EARLY=0; 4 laps): fps 32.78, 1% 26.0, 0.1% 23.3, longest 43.0 (worst 46.0), >50 0, CPU 407 ms, card 28.63 + 2.00 ms

## 2026-12-27 07:55 - q12: what the geometry pass costs; q13: structures built early, first try WRONG
- **q12 (3 laps, `LARP_PC_RENDER_COUNTS=1`, `pass_cost.py`):** 73,758 stretches of the passes with 5+ targets, fit 86%: triangles 50% (1.8 ns each, in passes of depth alone 0.05), draws 18% (0.31 us each on the card), begin and end of a stretch 17% (0.087 ms each), pixels 14% (0.40 ns each). A triangle costs about what four pixels cost: with under 2 pixels a triangle that is what one quad of shading would be. Not proven: it may be the 11 values each corner hands on.
- **Borders (`borders.py`):** 7 of that pass's stretches in a frame begin only because another list begins: 0.6 ms at most.
- **What the builds need (`builds_need.py`, `builds_early.py`, q8's frame):** of 356 inputs of triangles 36 are written in the frame (skinning), 320 lie in buffers the engine says the card never writes (bind bit 0x80 clear). Those need not wait for the graphics queue.
- **q13 (9 laps, traced):** built early: main queue still 0.02 ms a frame, but 28.2 fps against 32.8: card 34.2 ms against 28.6. All of it in passes that send rays (GatherVBuffer 0.22 -> up to 3.1 ms, rising through a lap, gone at the next start): structures of triangles that were not there yet.
- **Cause:** the engine hands its lists in before the processor is through, and has the graphics queue wait for a word once a frame (17,100 waits, 16,567 words of the processor's). The early list did not wait for it. Mended, with a test that fails without it. q14 measures it.

### 2026-12-27 07:17 local: session q14, 7 laps in one start, the first to warm up, not in the averages (written by session.py), setting dq4, run 20261227T100957Z-2b8cd177: 4K: as q13, early structures wait for the processor's words now
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | early | 29.3 | 22.1 | 20.4 | 48.9 | 0 | 428 | 32.9 | 34.2 |  |
| 2 | early | 27.3 | 22.1 | 20.7 | 48.2 | 0 | 405 | 35.6 | 36.8 |  |
| 3 | behind | 33.0 | 27.3 | 25.1 | 39.8 | 0 | 394 | 28.7 | 30.3 |  |
| 4 | behind | 32.9 | 26.6 | 25.2 | 39.7 | 0 | 394 | 28.7 | 30.5 |  |
| 5 | early | 29.1 | 23.7 | 21.2 | 47.2 | 0 | 415 | 32.9 | 34.1 |  |
| 6 | early | 30.0 | 23.7 | 22.1 | 45.2 | 0 | 418 | 32.2 | 33.4 |  |
| 7 | behind | 32.9 | 27.1 | 24.8 | 40.4 | 0 | 397 | 28.7 | 30.4 |  |
- **early** (LARP_PC_RAYS_EARLY=1; 3 laps): fps 28.78, 1% 23.2, 0.1% 21.3, longest 46.9 (worst 48.2), >50 0, CPU 413 ms, card 33.55 + 1.21 ms
- **behind** (LARP_PC_RAYS_EARLY=0; 3 laps): fps 32.95, 1% 27.0, 0.1% 25.0, longest 39.9 (worst 40.4), >50 0, CPU 395 ms, card 28.70 + 1.72 ms

### 2026-12-27 07:25 local: session q15, 2 laps in one start (written by session.py), setting dq4f, run 20261227T102237Z-132c77fb: 4K: what structures are made of, looked at when they are recorded and three frames later
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | check | 31.9 | 19.8 | 13.0 | 77.0 | 3 | 421 | 28.8 | 31.3 | buffers 41, making textures 31, handing the picture over 6 |
| 2 | check | 32.1 | 15.4 | 9.4 | 106.0 | 13 | 400 | 28.6 | 31.1 | buffers 115, making textures 71, handing the picture over 14 |
- **check** (LARP_PC_RAYS_AHEAD=1; 2 laps): fps 32.03, 1% 17.6, 0.1% 11.2, longest 91.5 (worst 106.0), >50 16, CPU 410 ms, card 28.73 + 2.48 ms

### 2026-12-27 07:38 local: session q16, 9 laps in one start, the first to warm up, not in the averages (written by session.py), setting dq4, run 20261227T102844Z-ee264c4d: 4K: as q14, early structures in lists of their own
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | early | 31.3 | 25.3 | 23.3 | 42.9 | 0 | 428 | 30.5 | 32.1 |  |
| 2 | early | 32.9 | 28.1 | 25.2 | 39.6 | 0 | 404 | 29.1 | 30.6 |  |
| 3 | behind | 32.7 | 28.2 | 26.5 | 37.8 | 0 | 400 | 28.8 | 30.6 |  |
| 4 | behind | 32.4 | 25.7 | 24.3 | 41.1 | 0 | 406 | 29.1 | 31.1 |  |
| 5 | early | 32.7 | 25.6 | 21.9 | 45.6 | 0 | 396 | 28.7 | 30.4 |  |
| 6 | early | 32.8 | 28.4 | 27.1 | 36.9 | 0 | 398 | 29.3 | 30.7 |  |
| 7 | behind | 32.7 | 28.2 | 26.5 | 37.7 | 0 | 392 | 28.7 | 30.5 |  |
| 8 | behind | 32.5 | 26.9 | 23.7 | 42.3 | 0 | 414 | 29.1 | 30.9 |  |
| 9 | early | 32.8 | 27.9 | 25.8 | 38.8 | 0 | 412 | 28.8 | 30.4 |  |
- **early** (LARP_PC_RAYS_EARLY=1; 4 laps): fps 32.80, 1% 27.5, 0.1% 25.0, longest 40.2 (worst 45.6), >50 0, CPU 403 ms, card 28.98 + 1.56 ms
- **behind** (LARP_PC_RAYS_EARLY=0; 4 laps): fps 32.58, 1% 27.3, 0.1% 25.2, longest 39.7 (worst 42.3), >50 0, CPU 403 ms, card 28.93 + 1.84 ms

### 2026-12-27 07:43 local: session q17, 3 laps in one start (written by session.py), setting dq4, run 20261227T104023Z-057a20d5: pictures in motion: all of today's on (new) and off (old); not for speed
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | new | 32.8 | 26.7 | 24.1 | 41.5 | 0 | 392 | 29.0 | 30.5 |  |
| 2 | old | 31.7 | 27.2 | 25.7 | 38.9 | 0 | 401 | 28.7 | 31.5 |  |
| 3 | old | 31.8 | 26.8 | 25.0 | 40.0 | 0 | 403 | 28.5 | 31.3 |  |
- **new** (LARP_PC_RAYS_EARLY=1, LARP_PC_RAYS_AHEAD=1, LARP_PC_RAYS_SPLIT=1; 1 laps): fps 32.84, 1% 26.7, 0.1% 24.1, longest 41.5 (worst 41.5), >50 0, CPU 392 ms, card 28.95 + 1.52 ms
- **old** (LARP_PC_RAYS_EARLY=0, LARP_PC_RAYS_AHEAD=0, LARP_PC_RAYS_SPLIT=0; 2 laps): fps 31.76, 1% 27.0, 0.1% 25.4, longest 39.4 (worst 40.0), >50 0, CPU 402 ms, card 28.61 + 2.81 ms

## 2026-12-27 08:00 - The last wait of the main queue: 0.58 -> 0.17 ms a frame (q14-q17, quick builds, 4K)
**The cause given above for q13 (the processor's word) was WRONG.** The wait for that word was missing and is right to have, but q14 with it was as slow (28.8 against 33.0 fps). q15 (`LARP_PC_RAYS_EARLY_CHECK=1`, 2 laps, its stutters are the tool's own): 200,291 inputs looked at when recorded and 3 frames later: the card had all of them, none changed.
- **Real cause, my own fault:** the side list was often still open from the engine's call before, with skinned models in it. New structures went into it and ALL of it was marked early: models were built before their skinning and brought up to date from there. Early ones have their own list now, in front of what waits. The test shows [true, true] without the mend, [true, false, true] with it.
- **q16 (9 laps, the first not counted, 4 each):** early 32.80 fps, 1% 27.5, 0.1% 25.0, CPU 403 ms, card 28.98 + 1.56 ms; behind 32.58, 27.3, 25.2, 403, 28.93 + 1.84. Passes with rays as always (0.2 ms). Trace: main queue still 0.17 ms a frame. +0.2 fps is within what laps differ by. On by default (`LARP_PC_RAYS_EARLY=0`: as before).
- **q17 (3 laps, 27 pictures at night, today's three changes on in one lap and off in two):** nothing broken seen. By day: not looked at.
- **At 4K there is no gap worth closing any more:** main queue 0.17 ms, the card waits for the processor 0.01 ms. More frames now come only from less work on the card. First: the geometry pass, 6.1 ms, half of it by its number of triangles.

### 2026-12-27 07:57 local: session q18, 4 laps in one start (written by session.py), setting dq4p, run 20261227T105257Z-247f6098: 4K: 242 pairs of the geometry pass hand on their numbers in fewer values (pictures in the first lap)
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | packed | 35.5 | 30.2 | 27.1 | 36.9 | 0 | 372 | 24.8 | 28.1 |  |
| 2 | packed | 35.7 | 30.9 | 27.6 | 36.3 | 0 | 373 | 24.8 | 28.0 |  |
| 3 | packed | 35.7 | 28.4 | 26.4 | 37.9 | 0 | 369 | 24.7 | 28.0 |  |
| 4 | packed | 35.5 | 26.9 | 24.4 | 40.9 | 0 | 379 | 24.7 | 28.2 | memory from Windows 22, buffers 6, making textures 1 |
- **packed** (LARP_PC_RAYS_AHEAD=1; 4 laps): fps 35.61, 1% 29.1, 0.1% 26.4, longest 38.0 (worst 40.9), >50 0, CPU 373 ms, card 24.75 + 3.31 ms

### 2026-12-27 08:02 local: session q19, 4 laps in one start (written by session.py), setting dq4, run 20261227T105735Z-cd12a120: 4K: as q18, pairs as they were
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | asbefore | 32.8 | 27.9 | 26.8 | 37.3 | 0 | 404 | 28.9 | 30.4 |  |
| 2 | asbefore | 33.0 | 28.4 | 26.6 | 37.6 | 0 | 402 | 28.8 | 30.3 |  |
| 3 | asbefore | 32.9 | 26.5 | 23.9 | 41.8 | 0 | 395 | 28.6 | 30.3 |  |
| 4 | asbefore | 32.7 | 24.5 | 23.1 | 43.4 | 0 | 412 | 28.8 | 30.7 | handing the picture over 6, buffers 3, making textures 1 |
- **asbefore** (LARP_PC_RAYS_AHEAD=1; 4 laps): fps 32.87, 1% 26.8, 0.1% 25.1, longest 40.0 (worst 43.4), >50 0, CPU 403 ms, card 28.78 + 1.63 ms

## 2026-12-27 08:15 - q18: fewer values between mesh and pixel programs: BROKEN PICTURE, its numbers are VOID
- Bench `what_a_small_triangle_costs` (no game, 1.05 M triangles of 1.5 pixels, six targets): seen 1.05 ns with 6 values, 1.36 with 8, 2.08 with 11, 2.49 with 14; hidden 0.84 / 1.04 / 1.41 / 1.79. Marking single triangles as culled gives nothing at 11 values. The game's pass: 8.9 values, 6.0 would do; by the bench 0.93 ms a frame.
- `pack_values.py` packed 242 of 250 pairs; its check of the program texts passed all. q18 (4 laps): 35.6 fps, card 24.8 ms, against 32.9 and 28.8 in q19 without. **But roads, walls and signs are black: part of that is light that was not worked out. Not a result.** `LARP_PC_PACKED_FILE` is set in the test row `dq4p` alone.
- Mistake: no comparison of drawn pictures before the laps. That comes first now.

### 2026-12-27 08:07 local: session q20, 1 laps in one start (written by session.py), setting dq4p, run 20261227T110621Z-77f350eb: pictures of the mended packed pairs
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | packed | 32.3 | 25.7 | 22.2 | 45.0 | 0 | 413 | 29.2 | 30.9 |  |
- **packed** (LARP_PC_RAYS_AHEAD=1; 1 laps): fps 32.27, 1% 25.7, 0.1% 22.2, longest 45.0 (worst 45.0), >50 0, CPU 413 ms, card 29.19 + 1.76 ms

### 2026-12-27 08:35 - Fewer values between mesh and pixel programs: DROPPED (q20, one lap, pictures)
- The black surfaces came from my file: what the mesh program hands on was marked "never written", and the driver believed it. Mended; 12 made-up pairs draw the same to the last bit (`packed_pairs_draw_what_they_drew`), and in the game the surfaces are back.
- **No gain:** the geometry pass took 6.26 ms with 242 packed pairs and 6.29 without (q20 and q19, first laps). In the broken q18 it took 0.90 ms: it hardly drew.
- **And a fault:** hatched dark patches on roads: changed programs come out with positions that differ in the last bits from those of the other passes, so depth no longer matches.
- Why the bench was wrong (0.93 ms promised): most likely the driver packs these values itself when it links the two programs; the bench's values were all full, which leaves it nothing to pack. Not checked.
- `v7k.packed` lies in `@WORK@/old\packed-pairs-20261227`; without it and without `LARP_PC_PACKED_FILE` the code does nothing.
- **For next time:** pictures of ONE lap before any numbers; and before something large is built, bound its worth in the game itself (leave the work out by a switch and look at the pass's time), for a bench of made-up programs promised four things today of which two were not there.

### 2026-12-27 08:13 local: session q21, 2 laps in one start (written by session.py), setting dq4f, run 20261227T111050Z-00c16c71: 4K: one frame with the time of each draw
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | one | 32.9 | 28.1 | 26.7 | 37.4 | 0 | 389 | 28.8 | 30.3 |  |
| 2 | one | 32.8 | 15.7 | 2.6 | 391.1 | 2 | 400 | 29.0 | 30.5 | asleep until the card was so far 54, making textures 10, buffers 9 |
- **one** (LARP_PC_RAYS_AHEAD=1; 2 laps): fps 32.86, 1% 21.9, 0.1% 14.7, longest 214.3 (worst 391.1), >50 2, CPU 394 ms, card 28.89 + 1.52 ms

### 2026-12-27 08:23 local: session q22, 4 laps in one start (written by session.py), setting dq4f, run 20261227T111907Z-10cf221a: 4K: each frame's own times, for the single long ones
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | usual | 32.7 | 26.2 | 22.6 | 44.2 | 0 | 407 | 28.9 | 30.6 | making textures 18, buffers 18, handing lists over 1 |
| 2 | usual | 32.6 | 22.9 | 19.2 | 52.0 | 1 | 405 | 28.6 | 30.7 |  |
| 3 | usual | 32.9 | 25.0 | 23.4 | 42.7 | 0 | 400 | 28.7 | 30.5 |  |
| 4 | usual | 32.8 | 25.9 | 22.4 | 44.7 | 0 | 409 | 28.9 | 30.6 |  |
- **usual** (LARP_PC_RAYS_AHEAD=1; 4 laps): fps 32.77, 1% 25.0, 0.1% 21.9, longest 45.9 (worst 52.0), >50 1, CPU 405 ms, card 28.79 + 1.81 ms

### 2026-12-27 08:30 local: session q23, 4 laps in one start (written by session.py), setting dq4f, run 20261227T112544Z-80ea6dfc: 4K: where the graphics queue stands still in long frames
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | usual | 32.8 | 27.0 | 25.8 | 38.7 | 0 | 399 | 28.8 | 30.4 |  |
| 2 | usual | 33.0 | 25.0 | 23.4 | 42.8 | 0 | 403 | 28.7 | 30.3 |  |
| 3 | usual | 32.9 | 25.5 | 19.8 | 50.5 | 1 | 407 | 28.8 | 30.4 |  |
| 4 | usual | 33.3 | 27.8 | 25.6 | 39.0 | 0 | 406 | 28.7 | 30.2 |  |
- **usual** (LARP_PC_RAYS_AHEAD=1; 4 laps): fps 33.01, 1% 26.4, 0.1% 23.7, longest 42.8 (worst 50.5), >50 1, CPU 404 ms, card 28.71 + 1.64 ms

### 2026-12-27 08:35 local: session q24, 1 laps in one start (written by session.py), setting dq4f, run 20261227T113255Z-064a166f: 4K: why the graphics queue stands still in long frames
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | usual | 33.0 | 27.6 | 26.2 | 38.2 | 0 | 413 | 28.8 | 30.3 |  |
- **usual** (LARP_PC_RAYS_AHEAD=1; 1 laps): fps 33.00, 1% 27.6, 0.1% 26.2, longest 38.2 (worst 38.2), >50 0, CPU 413 ms, card 28.77 + 1.50 ms

### 2026-12-27 08:39 local: session q25, 2 laps in one start (written by session.py), setting dq4f, run 20261227T113636Z-246a2796: 4K: who is late with the frame's list (trace, spans)
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | usual | 31.6 | 24.7 | 15.8 | 63.2 | 1 | 422 | 30.2 | 31.8 | buffers 122, making textures 118, asleep until the card was so far 84 |
| 2 | usual | 32.9 | 25.6 | 22.8 | 43.8 | 0 | 402 | 28.8 | 30.6 | buffers 470, making textures 340, memory from Windows 31 |
- **usual** (LARP_PC_RAYS_AHEAD=1; 2 laps): fps 32.25, 1% 25.1, 0.1% 19.3, longest 53.5 (worst 63.2), >50 1, CPU 412 ms, card 29.50 + 1.72 ms

### 2026-12-27 08:53 local: session q26, 1 laps in one start (written by session.py), setting dq4f, run 20261227T115149Z-c1d79ff4: 4K: the processor's side of late lists (trace from 9 s, job log)
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | usual | 31.4 | 23.4 | 13.7 | 72.9 | 1 | 426 | 30.4 | 32.1 | making textures 446, buffers 417, asleep until the card was so far 346 |
- **usual** (LARP_PC_RAYS_AHEAD=1; 1 laps): fps 31.39, 1% 23.4, 0.1% 13.7, longest 72.9 (worst 72.9), >50 1, CPU 426 ms, card 30.37 + 1.72 ms

### 2026-12-27 09:00 local: session q27, 3 laps in one start (written by session.py), setting dq4f, run 20261227T115718Z-dc4bcd00: 4K: each pass the title records, in frames with a late list
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | usual | 32.5 | 26.0 | 24.6 | 40.6 | 0 | 405 | 29.0 | 30.7 | making textures 296, buffers 281, handing the picture over 32 |
| 2 | usual | 32.8 | 25.4 | 21.9 | 45.7 | 0 | 412 | 29.0 | 30.6 | buffers 412, making textures 309, handing the picture over 57 |
| 3 | usual | 32.9 | 26.6 | 24.3 | 41.2 | 0 | 393 | 28.8 | 30.4 | buffers 323, making textures 254, handing lists over 30 |
- **usual** (LARP_PC_RAYS_AHEAD=1; 3 laps): fps 32.74, 1% 26.0, 0.1% 23.6, longest 42.5 (worst 45.7), >50 0, CPU 403 ms, card 28.91 + 1.65 ms

### 2026-12-27 09:07 local: session q28, 2 laps in one start (written by session.py), setting dq4f, run 20261227T120507Z-f56ab5d7: 4K: what the title's threads sleep for
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | usual | 32.8 | 25.8 | 20.2 | 49.6 | 0 | 408 | 28.7 | 30.5 | making textures 380, buffers 375, handing the picture over 39 |
| 2 | usual | 32.8 | 28.3 | 27.3 | 36.7 | 0 | 406 | 29.0 | 30.5 | making textures 43, buffers 42, handing the picture over 8 |
- **usual** (LARP_PC_RAYS_AHEAD=1; 2 laps): fps 32.79, 1% 27.1, 0.1% 23.7, longest 43.1 (worst 49.6), >50 0, CPU 407 ms, card 28.87 + 1.63 ms

### 2026-12-27 09:12 local: session q29, 2 laps in one start (written by session.py), setting dq4f, run 20261227T120949Z-361b05d2: 4K: the life of each list
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | usual | 32.9 | 28.1 | 27.2 | 36.8 | 0 | 402 | 28.9 | 30.4 | buffers 133, making textures 127, handing the picture over 37 |
| 2 | usual | 32.9 | 27.9 | 25.7 | 38.8 | 0 | 403 | 28.9 | 30.4 | buffers 145, making textures 124, handing the picture over 24 |
- **usual** (LARP_PC_RAYS_AHEAD=1; 2 laps): fps 32.86, 1% 28.0, 0.1% 26.5, longest 37.8 (worst 38.8), >50 0, CPU 402 ms, card 28.93 + 1.52 ms

### 2026-12-27 09:40 - Why 4K frames are long: the card runs dry in them (q21 to q29, quick builds, setting dq4f, 2.30 GHz)
**Correction:** "gaps closed, 0.17 ms a frame" was an AVERAGE. In long frames (over 3 ms longer than those around) the graphics queue stood still 8.6 ms, usual ones 1.0 (q23); the card worked no more in them than in others (27.9 against 28.5 ms).
- **The file of single frames was wrong until 82377369:** a line held half of the next frame's work. Everything read from it before (long frames have "+4.5 ms of work spread widely", triangle builds +0.74, geometry +0.57) is VOID.
- About half of it: the processor hands a list over late. The other half: handed over in time, no wait seen; in q24 mostly in the first seconds of the lap. Not explained.
- **The chain (q26, q27):** the title begins to record frame N when the card is through with the second batch of frame N-1 (1.9 ms into it; it sleeps 4.5 ms a frame for that), prepares 5.8 ms, then records 75 to 93 passes on 8 threads: 18.2 ms, 23.5 in frames with a late list. Phase 69 alone takes 14.3 (17.7), 13 passes of phase 21 begin only behind it. More than 8 recorders are not possible (one bit each in a byte of the title's).
- Lists 22 to 40 go out in one call when the last is closed. The list the card stands still for was closed 9.3 ms before.
- **`list_play.py`: a play of the card and the title's wait with measured lists.** It gives back q29 (33.30 fps, 1% 27.9; measured 33.25, 27.7). What it says, fps / 1% low:
  as it is 33.30 / 27.9; lists sent in order as soon as closed 33.33 / 27.9; sent while recorded 33.34 / 28.0; recording 15% shorter 33.32 / 28.2; never late 33.45 / 29.1; card 10% faster 36.16 / 27.2; that and recording 15% shorter 36.21 / 27.6.
  **So: not built:** handing lists over sooner. Shortening the preparation is not modelled right in it (the title's readiness does not move with it): do not use those rows.
- q29 was a good session (few late lists; q25 and q27 had many): the play should be fed a bad one before anything is ruled out for good.
- Slowest 1% of q29: about half are heavy for the card (34 to 36 ms of work), half late.
- Threads beside the recorders on the same core: 22 to 27% of the time, no more in the heavy stretch. Not the cause.
- **Each draw of one real frame timed alone (q21, `draw_times.py`):** six-target pass: 1,222 hidden draws take 26% of its time, 1,585 empty ones 0.8%; depth-only passes: hidden 57%. If it holds when draws overlap: 1.6 of 6.3 ms and 0.6 of 1.1. Not proven in the game.
- Runs: 9 sessions, 20 laps. One unpacking hung 9 minutes (symbol paths not set, not under guard.py).
- New: `LARP_PC_RENDER_SHEET_TIMES`, `LARP_SUBRENDER_TIMES_FILE`, `LARP_PC_RENDER_LISTS`, lines W/S/L in the file of single frames; `LARP_TRACE_DELAY` for `-Trace`; scripts pause_why, late_where, late_list, gap_chain, pass_waves, pass_tail, pass_cycle, sleep_place, list_life, list_play, sibling, draw_times.

### 2026-12-27 09:22 local: session q30amd, 2 laps in one start (written by session.py), setting dq4amd, run 20261227T122007Z-541e9823: 4K: frame generation: amd
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | amd | 32.7 | 28.8 | 25.6 | 39.1 | 0 | 389 | 26.5 | 30.7 |  |
| 2 | amd | 33.0 | 28.8 | 28.4 | 35.2 | 0 | 384 | 26.2 | 30.3 |  |
- **amd** (LARP_PC_RAYS_AHEAD=1; 2 laps): fps 32.85, 1% 28.8, 0.1% 27.0, longest 37.2 (worst 39.1), >50 0, CPU 386 ms, card 26.32 + 4.20 ms

### 2026-12-27 09:25 local: session q30off, 2 laps in one start (written by session.py), setting dq4off, run 20261227T122249Z-d20f482e: 4K: frame generation: off
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | off | 18.5 | 14.4 | 13.7 | 73.2 | 719 | 781 | 24.7 | 27.3 |  |
| 2 | off | 18.6 | 14.8 | 14.3 | 69.8 | 711 | 772 | 24.4 | 26.7 | buffers 7, making textures 4, pages 0 |
- **off** (LARP_PC_RAYS_AHEAD=1; 2 laps): fps 18.55, 1% 14.6, 0.1% 14.0, longest 71.5 (worst 73.2), >50 1430, CPU 777 ms, card 24.57 + 2.45 ms

### 2026-12-27 09:30 local: session q31, 4 laps in one start (written by session.py), setting dq4amb, run 20261227T122552Z-cdf308b0: 4K: AMD's frame generation beside the next frame
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | beside | 33.1 | 28.5 | 25.0 | 40.1 | 0 | 402 | 28.6 | 30.2 |  |
| 2 | beside | 33.2 | 26.4 | 23.0 | 43.5 | 0 | 395 | 28.5 | 30.2 |  |
| 3 | beside | 33.3 | 28.5 | 27.3 | 36.7 | 0 | 398 | 28.6 | 30.1 |  |
| 4 | beside | 33.3 | 27.1 | 25.8 | 38.8 | 0 | 399 | 28.5 | 30.1 |  |
- **beside** (LARP_PC_RAYS_AHEAD=1; 4 laps): fps 33.21, 1% 27.6, 0.1% 25.2, longest 39.8 (worst 43.5), >50 0, CPU 399 ms, card 28.54 + 1.60 ms

### 2026-12-27 10:30 - Which lever is left at 4K: played and counted from kept data; frame generation measured (q30amd, q30off, q31)
**Correction to 09:40:** `list_play.py` had the jump between two laps in it and left out the first part of lap 1. On the laps of q29 alone (measured 32.86 fps, 1% 28.4; play gives 32.90, 28.5): sent in order 32.94 / 28.5; title starts 4 ms sooner 32.93 / 28.6; never late 33.01 / 29.0; card 10% faster 35.82 / 27.6; with that and starting 10 ms sooner 35.93 / 27.9. The verdict stands: none of these is worth building by itself. Use `--laps=a-b,c-d` and `FROM=`. Still one good session only.
- **Recording (q26 trace, `rec_cost.py`):** 118 ms of thread time a frame: 65 ours, 33 the title's, 14 the driver's. `stage` 12 ms own, 30 with calls; two lines of it (`run`, `words`) 3.2 ms each. Tuned many times already, no single big waste. Nothing changed.
- **Frames heavy for the card (`heavy_kinds.py`, 10,463 frames, heaviest 2%: 32.6 ms of graphics against 28.5):** geometry pass +1.55, ray structures beside it +1.45, shadow and depth +0.76.
- **New ray structures come in bursts (`build_bursts.py`):** 0 to 660,000 triangles a frame, 42% of them in 10% of the frames. But against the frames around, 100,000 to 200,000 cost +0.4 ms, more than that +1.4 ms (1.5% of frames). Even building: 1% low 26.6 -> 26.8. Not built.
- **Frame generation at 4K, direct drawing, 2.30 GHz, quick build v7dq, laps at night:**
| setting | laps | real fps | 1% low | 0.1% | CPU ms | note |
|---|---|---|---|---|---|---|
| Intel (dq4, q19) | 4 | 32.87 | 26.8 | 25.1 | 403 | q22 to q29: 32.3 to 33.0, 1% 25.0 to 28.0 |
| AMD 3.1.6 on the engine's queue (dq4amd) | 2 | 32.85 | 28.8 | 27.0 | 386 | 4.2 ms of the card not in our lists |
| **AMD beside the next frame (dq4amb, `LARP_FG_BESIDE=1`)** | 4 | **33.21** | 27.6 | 25.2 | 399 | GPU 149 W, CPU 93 W; +1% |
| none (dq4off) | 2 | 37.1 | 29.2 | 28.0 | 388 | session.py halves the rate without generated pictures: its 18.55 fps, 14.6, 14.0 and 777 ms are doubled or halved here |
  So generation costs 3.5 ms a real frame with Intel's, 3.2 with AMD's beside. Single sessions one after the other, not alternating; the lows differ by as much from lap to lap.
- Pictures of AMD's beside: 9 at night, no fault seen (`shots\q31-sheet.jpg`). Moving pictures and the generated ones by themselves not judged. The play build still uses Intel's.

### 2026-12-27 09:35 local: session q32, 2 laps in one start (written by session.py), setting dq4a, run 20261227T123313Z-2aac0583: 4K: the title's own async compute, five recorders
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | async | 28.8 | 21.6 | 20.7 | 48.3 | 0 | 412 | 25.3 | 35.2 | making textures 975, buffers 868, handing lists over 187 |
| 2 | async | 29.2 | 22.4 | 21.5 | 46.4 | 0 | 407 | 25.3 | 34.3 | buffers 815, making textures 654, handing lists over 161 |
- **async** (LARP_PC_RAYS_AHEAD=1; 2 laps): fps 28.98, 1% 22.0, 0.1% 21.1, longest 47.4 (worst 48.3), >50 0, CPU 410 ms, card 25.32 + 9.46 ms

### 2026-12-27 09:39 local: session q33, 2 laps in one start (written by session.py), setting dq4s, run 20261227T123706Z-993fc89c: 4K: five recorders without async compute
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | sync | 30.3 | 22.0 | 21.0 | 47.6 | 0 | 398 | 27.3 | 33.1 | buffers 791, making textures 784, pages 64 |
| 2 | sync | 30.4 | 22.3 | 20.4 | 49.1 | 0 | 404 | 27.3 | 33.0 | buffers 764, making textures 591, pages 71 |
- **sync** (LARP_PC_RAYS_AHEAD=1; 2 laps): fps 30.34, 1% 22.2, 0.1% 20.7, longest 48.3 (worst 49.1), >50 0, CPU 401 ms, card 27.27 + 5.78 ms

### 2026-12-27 09:50 local: session q35, 1 laps in one start (written by session.py), setting dq4a, run 20261227T124849Z-cc311495: 4K: which passes have to do with async compute
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | watch | 28.5 | 20.2 | 17.2 | 58.1 | 3 | 407 | 25.4 | 35.6 | making textures 922, buffers 913, handing lists over 210 |
- **watch** (LARP_PC_RAYS_AHEAD=1; 1 laps): fps 28.55, 1% 20.2, 0.1% 17.2, longest 58.1 (worst 58.1), >50 3, CPU 407 ms, card 25.41 + 10.16 ms

### 2026-12-27 10:04 local: session q39, 2 laps in one start (written by session.py), setting dq4n, run 20261227T130215Z-861e3df7: 4K: five recorders, async without the split phases' features
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | dq4n | 28.7 | 20.2 | 14.3 | 70.1 | 2 | 422 | 25.7 | 35.4 | making textures 924, buffers 825, handing lists over 179 |
| 2 | dq4n | 29.1 | 21.6 | 19.4 | 51.5 | 1 | 408 | 25.8 | 34.4 | buffers 786, making textures 639, handing lists over 153 |
- **dq4n** (LARP_PC_RAYS_AHEAD=1; 2 laps): fps 28.89, 1% 20.9, 0.1% 16.8, longest 60.8 (worst 70.1), >50 3, CPU 415 ms, card 25.77 + 9.16 ms

### 2026-12-27 10:22 local: session q46, 0 laps in one start (written by session.py), setting dq4h, run 20261227T132143Z-f9137e40: 4K: three lent contexts, nothing reported as a task ends
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|

### 2026-12-27 10:25 local: session q47, 1 laps in one start (written by session.py), setting dq4h, run 20261227T132331Z-db556c4e: 4K: three lent contexts, in the queue's order
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | dq4h | 30.2 | 21.2 | 18.5 | 54.0 | 2 | 427 | 26.4 | 33.0 | making textures 1066, buffers 1015, handing lists over 236 |
- **dq4h** (LARP_PC_RAYS_AHEAD=1; 1 laps): fps 30.17, 1% 21.2, 0.1% 18.5, longest 54.0 (worst 54.0), >50 2, CPU 427 ms, card 26.43 + 6.58 ms

### 2026-12-27 10:29 local: session q48, 3 laps in one start (written by session.py), setting dq4g, run 20261227T132559Z-17bc60b9: 4K: async beside eight recorders, only the seven tasks that send most
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | dq4g | 31.6 | 25.3 | 24.2 | 41.3 | 0 | 425 | 27.5 | 31.6 | making textures 549, buffers 506, asleep until the card was so far 164 |
| 2 | dq4g | 31.9 | 25.6 | 23.3 | 43.0 | 0 | 417 | 27.6 | 31.5 | buffers 547, making textures 382, asleep until the card was so far 146 |
| 3 | dq4g | 32.0 | 25.9 | 24.0 | 41.7 | 0 | 407 | 27.6 | 31.2 | buffers 485, making textures 371, asleep until the card was so far 253 |
- **dq4g** (LARP_PC_RAYS_AHEAD=1; 3 laps): fps 31.84, 1% 25.6, 0.1% 23.8, longest 42.0 (worst 43.0), >50 0, CPU 416 ms, card 27.58 + 3.85 ms

### 2026-12-27 10:32 local: session q49, 2 laps in one start (written by session.py), setting dq4g, run 20261227T133014Z-86fc576a: 4K: async lent, without task 203
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | dq4g | 31.7 | 25.6 | 20.3 | 49.2 | 0 | 412 | 27.4 | 31.4 | buffers 434, making textures 392, asleep until the card was so far 147 |
| 2 | dq4g | 31.5 | 25.6 | 24.5 | 40.8 | 0 | 418 | 27.6 | 31.8 | buffers 459, making textures 367, asleep until the card was so far 140 |
- **dq4g** (LARP_PC_RAYS_AHEAD=1; 2 laps): fps 31.61, 1% 25.6, 0.1% 22.4, longest 45.0 (worst 49.2), >50 0, CPU 415 ms, card 27.53 + 4.07 ms

### 2026-12-27 10:35 local: session q50, 2 laps in one start (written by session.py), setting dq4j, run 20261227T133259Z-1d0648de: 4K: async lent, without task 203
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | dq4j | 31.5 | 24.8 | 23.3 | 43.0 | 0 | 414 | 27.4 | 31.6 | making textures 567, buffers 486, asleep until the card was so far 129 |
| 2 | dq4j | 31.4 | 25.1 | 23.1 | 43.2 | 0 | 424 | 27.2 | 31.9 | buffers 518, making textures 424, asleep until the card was so far 126 |
- **dq4j** (LARP_PC_RAYS_AHEAD=1; 2 laps): fps 31.46, 1% 25.0, 0.1% 23.2, longest 43.1 (worst 43.2), >50 0, CPU 419 ms, card 27.28 + 4.49 ms

### 12/27 10:36 - The title's async compute at 4K beside eight recorders (q32 to q50): works, does not pay, stays off

All quick builds, fast-drive-short, 2.30 GHz, 3840x2160 output, 1920x1088 drawn, XeSS 2x, night. fps are real frames; averages leave the first lap out where there was more than one. CPU W and GPU W were not read for these laps.

| session | recorders | async | laps | fps | 1% | 0.1% | CPU ms | graphics queue works | its gaps |
|---|---|---|---|---|---|---|---|---|---|
| q29 | 8 | off (baseline dq4f) | 2 | 32.86 | 28.0 | 26.5 | 402 | 28.93 | 1.52 |
| q33 | 5 | off | 2 | 30.34 | 22.2 | 20.7 | 401 | 27.27 | 5.78 |
| q32 | 5 | the title's own | 2 | 28.98 | 22.0 | 21.1 | 410 | 25.32 | 9.46 |
| q39 | 5 | without the split phases' features (NOT=840c) | 2 | 28.89 | 20.9 | 16.8 | 415 | 25.77 | 9.16 |
| q47 | 8 | 3 contexts lent, NOT=840c, labels recorded | 1 | 30.17 | 21.2 | 18.5 | 427 | 26.43 | 6.58 |
| q48 | 8 | 3 lent, culling off too (NOT=840e) | 3 | 31.84 | 25.6 | 23.8 | 416 | 27.58 | 3.85 |
| q49 | 8 | the same without task 203 | 2 | 31.61 | 25.6 | 22.4 | 415 | 27.53 | 4.07 |
| q50 | 7 | 4 lent, without task 203 | 2 | 31.46 | 25.0 | 23.2 | 419 | 27.28 | 4.49 |

**Verdict:** async takes 1.4 to 1.7 ms off the graphics queue's work, but its gaps grow by 2.3 to 3 ms, and recorders wait 10 to 18 ms a frame (all threads) for a context. Net 1.0 to 1.4 fps slower. Likely why the gaps grow (not proven by a trace): async segments go to the card strictly in the tasks' order, so a finished one waits for every earlier task. The five-recorder pair q32/q33 had said the same before anything was built (async 1.4 fps slower with the same threads): that should have ended it. Pictures of q47 (5 night views) clean; day not looked at.

**Found out about the title (retail 1.0.2.1), for whoever tries again:**
- Limit of twelve = the table in each texture's record: `rec+0x84 + 8*(12*subresource + place)`, place = `ctx+0x12190`; baked into about a hundred functions. A second table of 4 bytes a place (`+0x50`) and one of 0x1e0 bytes a place exist as well. `ctx+0x1275c` is something else (2460 of them). Idea not built: all records in one block of S bytes, extra contexts get place S/8+k and land in a second block.
- The queue at `title+0x75E7088` has 64 entries of 32 bytes and goes strictly by order (`task+0x2C`). Every task has to report at its END, an empty segment too; a graphics task may hang a signal on its own entry before that (`0x4e39eb0`).
- `0x522DDA0` answers whether a feature goes to async (bits; 2 = culling, 0x200 = task 17). Tasks 78, 82, 58, 201 and 221 send async work without asking.

**Failed starts on the way:** q34, q36, q37, q38, q40 to q46: null context (q34, q37), wrong limit raised (q38), queue waiting for a report nobody made (q36, q40 to q42), report made too early (q43 to q45), tasks holding contexts while waiting for each other (q46). The game's crash reporter ran in q34, q37, q38 and q46; its only way out is WinHTTP, which the runner refuses for every host but this PC (`larp-hle` `net.rs`; read in the code, the refusal itself is only logged at debug level).

**Code:** 906d1fa7, off by default (`LARP_SUBRENDER_ASYNC`, `_PHASES`, `_NOT`). Tools that stay: `LARP_PC_RENDER_LABELS_FILE` (who waits for whom when nothing goes to the card for 3 s), `labels_stuck.py`, `hang_look.sh` (every thread's stack in a standstill), `hang_title.py`, `place_uses.py`, `one_lap.sh`.

### 12/27 - Borders between command lists in the geometry pass: dropped

Off the game (`what_a_border_costs`): 20 to 32 us each, 9 to 18 of them needed anyway, so about 0.1 ms a frame to win. Not built.

### 12/27 11:00 - What the geometry pass waits for at 4K: changes of shaders (no game started; kept data and one bench)

- **Kept frame q21 (`draw_times.py`, `draw_fit.py`):** in the six-target pass a draw timed alone costs about 10 us whatever it draws: 33.2 of 35.0 ms. Triangles 0.7, pixels 1.1. In the game the pass takes 6.3 ms for 2.2 M triangles and 3.1 M pixels, far below what the card can do.
- **Idea:** an RX 6800 keeps about eight sets of draw settings in flight (general knowledge of AMD cards, not looked up), and a change of shaders takes a new one: 10 us / 8 = 1.26 us a change.
- **Off the game (`what_a_change_costs`, e28e0eb8):** 3,200 mesh draws, six targets, 16 pipelines. Another one at every draw: 1.28 us a change (1 group a draw), 0.6 to 1.7 with 4 groups; two in a row 0.7 to 0.9; four and more next to nothing. NOISY: with 4 groups the same setting gave 4.2 and 6.5 ms, single rows there mean little.
- **In the frame:** 4,874 draws (3,289 draw something), 117 shader pairs, 1,308 changes within the lists; 162 if each list were sorted by pair. Of 1,065 changes between draws that draw something, 844 follow one or two draws in a row. **Estimate: 0.6 to 1.1 ms a frame of 28.6. Not proven in the game.**
- **Open before anything is built:** may the order be changed? Blending, depth test, stencil value of each pipeline are not in the listing; draws on the same depth (decals) keep their order only if they are not moved past each other. And what sorting costs the recorders.
- **Looked at and closed without a run:** ray structures (already beside, evening them out +0.2 fps on the 1% low); colour compression (textures are already made with the formats and uses they need only, `what_other_formats_cost`).
- **Mistake, stopped in time:** `what_a_draw_costs` was started without `HUSTLER_DRAWS_NOT="AS reads,AS,roots +"`; its amplification shaders hang this card. The start was blocked and never ran. That bench should leave them out by itself.

### 2026-12-27 - Sorting the joined draws by pipeline: may it be done, and built (ddaecdae, V7 source folder), no game yet
- **May the order change?** Read from the game's own list of pipelines (`scripts/pass_rules.py <list.txt> <*.pipelines>`): of 7,286 mesh draws of the kept frame 6,459 are solid, test the depth, write it, and do not ask for the stencil value. For those the nearest surface stays whoever comes first, IF they write the same channels: draws with different channel masks may not pass each other. Not moved: blended ones, those that test only, `stencil !=`. Depth bounds are off in all 30,182 mesh pipelines.
- **Left over, counted on that frame** (`scripts/sort_window.py`, exact masks): changes of pipeline 2,208 now; 1,543 with 16 held back, **1,338 with 32**, 1,212 with 64, 1,046 with no limit. Depth-only passes: 661 calls now, 294 with 32 (equal draws become neighbours and join).
- **Built:** `render/sorted.rs`, `LARP_PC_SORT=<most held back>` (live, off without it). Any other command, barrier, other targets or fixed state lets those held back go first. Also: the engine says "targets changed" with nearly every pipeline change; targets that are the same are not set again (always on).
- **Off the game:** two pipelines by turns over the same pixels, 12 draws: 12 calls as they come, 4 sorted, same picture. All renderer tests but the two old failures pass.
- **Known limit:** two surfaces of different pipelines at exactly the same depth: the last one drawn stays, and that may now be the other one. Look for flicker in the pictures.

### 2026-12-27 11:03 local: session q51, 1 laps in one start (written by session.py), setting dq4, run 20261227T140219Z-fcd75aeb: Pictures with joined draws sorted by pipeline, 32 held back
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | dq4 | 33.1 | 22.7 | 17.8 | 56.3 | 2 | 399 | 28.5 | 30.3 | making textures 8, buffers 5, memory from Windows 4 |
- **dq4** (LARP_PC_SORT=32; 1 laps): fps 33.09, 1% 22.7, 0.1% 17.8, longest 56.3 (worst 56.3), >50 2, CPU 399 ms, card 28.49 + 1.83 ms

### 2026-12-27 11:11 local: session q52, 7 laps in one start, the first to warm up, not in the averages (written by session.py), setting dq4f, run 20261227T140419Z-b655eabc: 4K: joined draws sorted by pipeline, 32 held back (sorted) against as they come (asis)
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | asis | 32.9 | 27.1 | 23.7 | 42.3 | 0 | 402 | 28.9 | 30.4 | making textures 293, buffers 195, handing the picture over 24 |
| 2 | asis | 32.8 | 25.3 | 22.8 | 43.8 | 0 | 406 | 28.8 | 30.5 | buffers 287, making textures 222, handing lists over 23 |
| 3 | sorted | 33.4 | 27.9 | 24.1 | 41.6 | 0 | 402 | 28.4 | 30.1 | buffers 205, making textures 203, handing the picture over 42 |
| 4 | sorted | 33.4 | 27.5 | 25.7 | 38.9 | 0 | 400 | 28.2 | 29.9 | buffers 146, making textures 133, memory from Windows 33 |
| 5 | asis | 33.1 | 28.2 | 26.3 | 38.1 | 0 | 390 | 28.7 | 30.3 | making textures 121, buffers 121, handing the picture over 44 |
| 6 | asis | 32.9 | 26.2 | 24.9 | 40.2 | 0 | 401 | 28.6 | 30.4 | buffers 233, making textures 194, handing lists over 20 |
| 7 | sorted | 33.6 | 28.2 | 26.8 | 37.3 | 0 | 389 | 28.2 | 29.8 | buffers 171, making textures 149, handing the picture over 20 |
- **asis** (LARP_PC_SORT=0; 3 laps): fps 32.91, 1% 26.6, 0.1% 24.7, longest 40.7 (worst 43.8), >50 0, CPU 399 ms, card 28.72 + 1.66 ms
- **sorted** (LARP_PC_SORT=32; 3 laps): fps 33.47, 1% 27.8, 0.1% 25.5, longest 39.2 (worst 41.6), >50 0, CPU 397 ms, card 28.28 + 1.64 ms
- **Verdict q52: sorting gains.** 33.47 against 32.91 real fps (+0.56), all three sorted laps above all three as they come; card 28.28 against 28.72 ms; 1% low 27.8 against 26.6 (laps overlap: 27.5 to 28.2 against 25.3 to 28.2), CPU the same (397, 399 ms). Quick build 73c448b0. Stills of q51 clean.
- **What still parts the groups** (`scripts/run_ends.py`, per 1,000 joined draws): changes of pipeline or signature 181 before, 105 sorted; draws held back are let go 80 times, 41 of them for other fixed state. Next: the stencil value goes with the draw, draws of one signature together, 64 held back against 32.

### 2026-12-27 11:22 local: session q53, 7 laps in one start, the first to warm up, not in the averages (written by session.py), setting dq4f, run 20261227T141514Z-335d0e3f: 4K: sorted draws with their own stencil value, 64 or 32 held back, against as they come
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | s64 | 33.5 | 27.6 | 25.2 | 39.7 | 0 | 406 | 28.2 | 29.9 | making textures 248, buffers 234, handing the picture over 31 |
| 2 | s64 | 33.4 | 28.3 | 26.1 | 38.3 | 0 | 401 | 28.3 | 30.0 | making textures 110, buffers 74, handing the picture over 14 |
| 3 | s32 | 33.5 | 27.7 | 25.7 | 38.9 | 0 | 411 | 28.2 | 29.8 | buffers 181, making textures 167, memory from Windows 30 |
| 4 | asis | 33.0 | 26.5 | 24.0 | 41.6 | 0 | 410 | 28.6 | 30.2 | buffers 185, making textures 150, handing the picture over 52 |
| 5 | asis | 32.9 | 26.2 | 24.7 | 40.5 | 0 | 408 | 28.8 | 30.4 | buffers 184, making textures 156, asleep until the card was so far 43 |
| 6 | s32 | 33.4 | 26.0 | 23.7 | 42.1 | 0 | 406 | 28.1 | 29.9 | buffers 303, making textures 260, handing the picture over 26 |
| 7 | s64 | 33.6 | 27.6 | 23.6 | 42.4 | 0 | 392 | 28.0 | 29.7 | making textures 236, buffers 231, handing the picture over 27 |
- **s64** (LARP_PC_SORT=64; 2 laps): fps 33.50, 1% 28.0, 0.1% 24.8, longest 40.4 (worst 42.4), >50 0, CPU 397 ms, card 28.16 + 1.69 ms
- **s32** (LARP_PC_SORT=32; 2 laps): fps 33.46, 1% 26.8, 0.1% 24.7, longest 40.5 (worst 42.1), >50 0, CPU 408 ms, card 28.15 + 1.73 ms
- **asis** (LARP_PC_SORT=0; 2 laps): fps 32.93, 1% 26.3, 0.1% 24.4, longest 41.0 (worst 41.6), >50 0, CPU 409 ms, card 28.70 + 1.63 ms
- **Verdict q53 (91db4f0b; two laps each):** sorted 33.50 (64) and 33.46 (32) against 32.93 real fps as they come: the gain of q52 again (+0.55), pictures clean. The stencil value going with the draw does what it should (held draws let go 47 or 36 times per 1,000 in place of 80; changes of pipeline or signature 98 and 92 in place of 105) and brings no more fps. **Sorting is used up.** `LARP_PC_SORT=64` is in all dq4 rows from here on: the new baseline is 33.5 real fps, 1% 28, card 28.2 ms and 1.7 ms of gaps.
- Not looked at: flicker in motion, by day.

## 2026-12-27 - Half of the "gaps" at 4K are our own present list, not waiting (q53, no new run)
- `scripts/pause_where.py <frames file>`: of 1.05 ms of pauses in a usual frame **0.59 ms stands in 99.6% of all frames, always 0.54 ms long (p90 0.60), right behind the frame's end.** A wait would vary. It is the list `screen.rs` sends for the present (`Air::fly`), which has no time marks: with Intel's generation it draws the whole 4K picture twice, once plain for Intel's library and once with the interface.
- The rest of a usual frame's pauses: 0.16 ms in front of `CS_InstanceRotationFixup` (82% of frames), 0.07 waiting for the ray structures' queue, 0.14 lists handed over late (in 1 to 2% of frames, 2.5 ms each).
- Idea, being checked: give Intel's library the engine's own picture, and lay the interface over it on the compute queue that shows the frames. Upper bound 0.54 ms a frame, 33.5 -> 34.1 fps. Condition: the engine must not write that picture again before it is read.

### 2026-12-27 11:38 local: session q54, 7 laps in one start, the first to warm up, not in the averages (written by session.py), setting dq4f, run 20261227T143113Z-d81f3c16: 4K: the two pictures for frame generation laid on a compute queue beside the next frame (beside) against drawn in front of it (front)
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | beside | 33.2 | 25.6 | 23.0 | 43.4 | 0 | 415 | 28.6 | 30.1 | making textures 429, buffers 414, handing lists over 38 |
| 2 | beside | 33.5 | 26.6 | 23.1 | 43.3 | 0 | 400 | 28.9 | 30.0 | making textures 248, buffers 219, handing the picture over 33 |
| 3 | front | 33.2 | 25.3 | 22.9 | 43.6 | 0 | 410 | 28.3 | 30.1 | buffers 457, making textures 355, handing lists over 39 |
| 4 | front | 33.2 | 25.4 | 22.7 | 44.1 | 0 | 414 | 28.1 | 30.1 | buffers 501, making textures 408, handing lists over 40 |
| 5 | beside | 33.4 | 27.9 | 27.2 | 36.8 | 0 | 413 | 28.9 | 30.0 | buffers 284, making textures 248, handing the picture over 29 |
| 6 | beside | 33.3 | 26.0 | 24.2 | 41.3 | 0 | 411 | 28.8 | 30.2 | buffers 426, making textures 367, handing lists over 38 |
| 7 | front | 33.5 | 26.0 | 24.6 | 40.7 | 0 | 405 | 27.9 | 29.8 | buffers 401, making textures 312, handing the picture over 40 |
- **beside** (LARP_FG_LAYER=1; 3 laps): fps 33.39, 1% 26.8, 0.1% 24.8, longest 40.5 (worst 43.3), >50 0, CPU 408 ms, card 28.88 + 1.16 ms
- **front** (LARP_FG_LAYER=0; 3 laps): fps 33.27, 1% 25.5, 0.1% 23.4, longest 42.8 (worst 44.1), >50 0, CPU 410 ms, card 28.14 + 1.87 ms
- **Verdict q54 (326fbb61): moved, not won.** The two pictures laid on a compute queue: 33.39 against 33.27 real fps, card 28.88 + 1.16 against 28.14 + 1.87 ms: what the gap loses the work beside it gains. Pictures clean, off the game the same to the bit. `LARP_FG_LAYER` stays off.
- **Found on the way:** the game never sends an interface of its own ("0 with something laid over the picture" in 14,399 frames). So the two 4K pictures are the same but for our panel: one can go. Being built: one full picture, and only the panel's rectangle twice.

### 2026-12-27 11:50 local: session q55, 7 laps in one start, the first to warm up, not in the averages (written by session.py), setting dq4f, run 20261227T144253Z-7100d4d7: 4K: one whole picture for frame generation and the panel alone twice (patches) against two whole ones (two)
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | patches | 33.4 | 27.2 | 23.8 | 42.0 | 0 | 402 | 28.3 | 29.9 | making textures 275, buffers 201, handing the picture over 22 |
| 2 | patches | 33.2 | 25.1 | 23.4 | 42.7 | 0 | 407 | 28.3 | 30.1 | buffers 346, making textures 308, handing the picture over 34 |
| 3 | two | 33.5 | 27.6 | 26.2 | 38.2 | 0 | 404 | 28.3 | 30.0 | buffers 209, making textures 198, handing the picture over 38 |
| 4 | two | 33.5 | 28.3 | 26.5 | 37.8 | 0 | 405 | 28.0 | 29.8 | buffers 175, making textures 136, handing the picture over 15 |
| 5 | patches | 33.5 | 27.6 | 25.8 | 38.8 | 0 | 407 | 28.2 | 29.9 | buffers 247, making textures 216, handing the picture over 43 |
| 6 | patches | 33.3 | 25.5 | 24.5 | 40.8 | 0 | 412 | 28.2 | 30.1 | buffers 491, making textures 411, handing the picture over 51 |
| 7 | two | 33.6 | 27.6 | 22.1 | 45.2 | 0 | 403 | 28.0 | 29.7 | buffers 244, making textures 204, asleep until the card was so far 51 |
- **patches** (LARP_FG_PATCHES=1; 3 laps): fps 33.35, 1% 26.0, 0.1% 24.6, longest 40.8 (worst 42.7), >50 0, CPU 409 ms, card 28.23 + 1.81 ms
- **two** (LARP_FG_PATCHES=0; 3 laps): fps 33.53, 1% 27.9, 0.1% 24.9, longest 40.4 (worst 45.2), >50 0, CPU 404 ms, card 28.10 + 1.71 ms
- **Verdict q55 (94ee46d2): no gain.** One whole picture and the panel's place alone 33.35, two whole ones 33.53 real fps; 1% 26.0 and 27.9; card 28.23 + 1.81 and 28.10 + 1.71 ms. Pictures clean. Off by default since the commit behind it; the installed quick build `larp-134-v7dq.exe` still has it on (`LARP_FG_PATCHES=0` turns it off).
- **Correction:** I wrote above that the steady 0.54 ms pause IS the two 4K pictures. Leaving most of one out took the session's median pause from 0.54 to 0.47 ms only, so drawing them is the smaller part of it. What the rest is, is not known.
- **State when the goal was cleared by the owner:** gained today: sorted draws, +0.55 real fps in two sessions. 4K baseline 33.5 real fps, 1% low 26 to 28, card 28.1 ms and 1.7 ms of gaps. Not looked at: flicker in motion and by day with sorted draws; no full build; play build and manual.ps1 not touched.

