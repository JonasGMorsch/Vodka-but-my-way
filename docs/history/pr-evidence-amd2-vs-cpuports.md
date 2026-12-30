# CPU-side fps changes on larpcity/larp v1.2.3-amd.2: A/B and trace (2026-12-07)

PC: Xeon E5-2696 v3 (Haswell-EP, 18C/36T, at its 140 W package limit), RX 6800 16 GB, 64 GB RAM, Windows 11.
Game: same save, same heavy city spot, Series S profile, 1280x720, FSR ultra performance, FG off. Both builds
from the same folder and shader cache; only larp.exe and LARP_DEFER_LISTS differ.
- plain: v1.2.3-amd.2 (dfb8574) built from source.
- PR: branch cpu-ports-amd2 = amd.2 + 3 commits (clzero/monitorx first-fault patch, audio off the title's threads,
  heap feed shards + deferred list translation), launched with LARP_DEFER_LISTS=1.

## Frame times (larp's own 5-second frame lines; xperf capture windows left out, they lag the game)

| Build | window (UTC) | 5 s lines | fps avg (min-max) | ms preparing | draws/frame | present median ms | p95 ms | p99 ms | longest ms |
|---|---|---|---|---|---|---|---|---|---|
| amd.2 plain (~7,100 draws) | 18:02:00-18:05:20 | 39 | 15.5 (13.8-16.7) | 7.4 | 7124 | 62.4 | 84.6 | 92.3 | 120.3 |
| amd.2 + PR, LARP_DEFER_LISTS=1 (~7,170 draws) | 18:21:45-18:26:45 | 60 | 36.6 (33.7-37.6) | 9.1 | 7184 | 26.8 | 39.2 | 42.1 | 61.8 |
| amd.2 plain (~9,200 draws, earlier view) | 17:56:15-18:01:00 | 55 | 18.1 (9.8-19.4) | 5.4 | 9289 | 52.4 | 76.1 | 86.3 | 136.1 |

Matched scene load (about 7,100-7,200 draws a frame): **15.5 -> 36.6 fps (x2.36)**, present median 62.4 -> 26.8 ms,
p99 92.3 -> 42.1 ms, longest 120 -> 62 ms. The plain build's earlier, heavier view (~9,200 draws) ran 18.1 fps.

Windows counters during play: plain larp 8.4 cores, CPU package 119 W, GPU 3D 66%; PR larp 15.6 cores, 144 W
(at the limit), GPU 3D 97%. Plain leaves CPU and GPU idle; with the PR both are full.

## Where the CPU time goes (xperf, 1 kHz samples, 5 s inside a 15 s capture, same spot)

| cores (1 kHz samples, 5 s) | amd2-dump.txt | amd2-ports-dump.txt |
|---|---|---|
| whole process | 8.56 | 15.31 |
| threads started by the title | 8.10 | 10.03 |
| list calls translated (larp_gpu::list::*) | 2.06 | 4.56 |
|   draw::State::bind | 1.07 | 2.42 |
|   HostList::marker | 0.19 | 0.36 |
|   string formatting (fmt::format_inner) | 0.14 | 0.23 |
| deferred translation (list::thin::) | 0.00 | 4.37 |
| heap feed (heapfeed::written) | 0.49 | 0.41 |
| mutex waits (Mutex::lock_contended) | 0.27 | 0.05 |
| WaitOnAddress | 0.29 | 0.38 |
| console instruction emulation | 0.15 | 0.00 |
|   VirtualQuery | 0.13 | 0.00 |
| APU Opus decode (apu::decode_into_scratch) | 0.19 | 0.26 |
| DSP (dsp::XDspSubmitCommand) | 0.08 | 0.00 |
| AMD driver (amdxc64) | 0.40 | 0.78 |
| D3D12Core | 0.52 | 1.05 |

- Title render workers spend ~37% of their time translating list calls inline in plain amd.2 (list::execute_indirect,
  draw::State::bind, stage_lists); with deferral that work (4.4 cores) runs on larp-list-N threads in parallel.
- Mutex contention (heap feed) 0.27 -> 0.05 cores; clzero emulation + VirtualQuery 0.28 -> 0 cores (Intel only);
  DSP leaves the title's threads.
- Still on the table: HostList::marker + string formatting per draw (~0.2-0.4 cores).

## Known issue seen on both builds (not from this PR)
On this RX 6800 the first frame in the world sometimes removes the device (0x887A0006): plain amd.2 1 of 2 starts,
PR build 1 of 2 starts; a restart gets in. Same symptom as the RDNA 2 ray-traced shadow crash that iceboerg00/larp-amd
4.5.1 learns around (its 4157f79); amd.2's d6fd4bf fix is in both builds.

## How to validate on your PC
1. Build both: `git checkout v1.2.3-amd.2 && cargo build --release -p larp` (keep it as larp.exe), then the PR branch
   (copy as larp-ports.exe). Same folder, same cache\, same save.
2. Load the save, stand at a busy city spot, same settings; play about 5 minutes on each build.
3. Read the log's 5-second lines ("NN fps, NN ms/frame ... NNNN draws/frame" and "times between presents ... median,
   95th, 99th, longest"), or the F9 panel (fps, 1% low). Compare windows with similar draws/frame.
4. Switches to isolate each part (PR build): LARP_DEFER_LISTS=0 (deferral off), LARP_APU_ASYNC=0, LARP_DSP_ASYNC=0,
   LARP_FEED_SHARDS=0, LARP_FEED_OUTSIDE_LOCK=0, LARP_PATCH_CLZERO=0 / LARP_PATCH_WAITS=0.
5. Optional trace (Windows Performance Toolkit, admin): `xperf -on PROC_THREAD+LOADER+PROFILE+CSWITCH -stackwalk
   Profile+CSwitch -SetProfInt 10000` ~15 s, `xperf -d trace.etl`, open in WPA: CPU Usage (Sampled) by thread
   and stack; look for larp_gpu::list:: on threads started by the game vs larp-list-N.

Logs: Larp-amd2\logs\play-20261207-150529-amd2.log, play-ports-20261207-152753.log; traces
victory-cache\xperf\amd2-720p-up.etl, amd2-ports-720p-up-b.etl.

## Port onto release/amd-v1.2.4 (branch cpu-ports-amd124, b29f6a1)

Same spot, 720p FSR Ultra Performance, FG off, Series S, RX 6800, 5 minutes each, xperf windows excluded.

| Build | window (UTC) | fps avg (min-max) | ms preparing | draws/frame | present median | p95 | p99 | longest |
|---|---|---|---|---|---|---|---|---|
| 1.2.4 plain (15c6efc) | 18:50:40-18:55:45 | 17.8 (17.2-18.4) | 7.0 | 6,881 | 54.0 | 73.5 | 80.7 | 100.3 |
| 1.2.4 + PR (b29f6a1) | 18:58:19-19:03:29 | 39.4 (25.6-40.3) | 6.3 | 8,646 | 25.0 | 34.0 | 36.9 | 1793.4 |

- The ported run drew ~25% more per frame at the same spot and still ran 2.2x.
- Two single stalls in the ported run (1.38 s at 18:58:52, 1.79 s at 19:02:00). The log says nothing about them.
- Load: plain 7.4 cores, 112 W, GPU 58%; ported 15.9 cores, 146 W, GPU 98.7%.
- Plain 1.2.4 xperf (5 s): process 7.62 cores, heapfeed::written 0.69, Mutex::lock_contended 0.43, clzero emulation 0.15. #1602 does not remove the heap-feed lock wait.
