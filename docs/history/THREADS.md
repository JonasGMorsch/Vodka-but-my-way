# Thread roles — names we use (tids change every run; identify by signature)

Title threads are unnamed ('-' in runNNN.threads.csv). Names below are OURS, given by what a thread does
in xperf traces (titlewait.py / threadcpu.py / spincorr.py). Example tids are from tprof254 (R254, PID 30004).

| our name | example tid | signature (how to find it) | notes |
|---|---|---|---|
| title-main | 21644 | named title-main in threads.csv | only 4.5% busy in transit |
| title-presenter | 26812 | presents; off-CPU 71% woken by title-streamer (wake site `…aeee6380`), 29% by victory-submit | 1.7% busy: it waits |
| title-streamer | 37368 | ~42% busy, 74% of samples at title site `0x7ff8b3e90c27` = KernelBase!SleepEx (poll loop); also calls dstorage::submit, xmem::unmap/show, thin::Front::hand_over | polls DirectStorage status entry 0; spins 6-100 ms each (494 in 25 s) |
| title-audio | 41228 | 90.6% busy; 48% in opus_pure via apu::process (XApuEnqueueCommand) | island with 47876, 48296, victory_XMA_decoder |
| title job workers | many | 19-29% kernel: SleepEx `…b3e90c27`, WaitForSingleObjectEx `…b10fc3c2`, SetEvent `…b3c842b6` | |
| dstorage 0..N | 36 threads | ours (dstorage.rs workers): zlib inflate 46%, bcpack 27%, file reads 9% | ~1 core total, 89% idle; woken by title-streamer's submit |
| victory-submit | named | the lane: ~39 of ~42 ms of the prison frame | |
| victory-land / relay / list / pipelines / filter / card-clock / late-wait / heap-sync / XMA_decoder | named | ours | |

Title addresses are inside victory-image-*.dll (recompiled title); KernelBase/ntdll addresses resolve with
scripts\symexp.py (bases are stable within one boot). Idea: have the runtime NAME title threads itself
(SetThreadDescription) once a role is recognized, so traces and threads.csv carry names.
