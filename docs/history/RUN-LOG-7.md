## 2026-12-29 16:33 - v8n (fat LTO of 650f4bd7) built; in manual.ps1 as `-Exe v8n.exe`, default still v8m
- **Not flown yet as this build, nor with the play pack.** Its code flew as quick builds: build21 5 min standing, build22 3 laps and a driving flight by turns. `cache\loop-fly\v8n-check.ps1` is ready (6 laps against v8m, one long flight): when no one is at the PC.
- **To watch in the first play:** a save, the pause menu, night, rain, indoors, fast camera turns (edges, brightness).

## 2026-12-29 16:35 - Frame N's lighting beside frame N+1's first batch: not as a whole (offline, `clash3.py 36 13`)
- N+1's first 14 lists write over **39 surfaces** that N's lists 36 to the end still read (depth, sky, fog and air volumes, ocean, wind, cloud shadows), 5 that N still writes, and **the lists of visible meshes (4.1 MB, `CS_BatchCullMeshlets`)** that N's shadows are drawn from: wrong or missing shapes, not only a frame's delay. FSR had one surface to care for.
- Left to look at: only a piece of the lighting (the irradiance cache, 4.5 ms) beside only N+1's depth pass; and the 1.44 ms at the frame's beginning on a compute queue.

## 2026-12-29 16:40 - The light cache alone beside N+1's first lists: hardly a clash, and hardly a gain (offline, `cache_apart.py`)
- Lists 0 to 4 of N+1 write over one page of 4 KiB of what it uses and read nothing it makes. But those five lists are only 0.45 ms of draws and culling, and the way from queue to queue costs 0.5 (measured off the game). Lists 0 to 13 (4.5 ms) write over 16 things it reads: sky, ambient light, cloud shadows.
- Its own frame reads its results at once (rays, probes, in the same lists), so nothing of frame N could go on meanwhile.
- **Not worth building as it is.** It would need copies of those 16 (small ones: sky and ambient light); to be weighed after v8n is proven.

## 2026-12-29 16:33 - The early jobs and the light cache: neither is worth building now (offline, `early.py`, `cache_early.py`; list order as run, times shared out from the log)
- **Early jobs on a compute queue:** 1.38 ms could go by their needs, but the two large groups (ocean 0.42, sky and wind 0.44) are needed after under 0.1 ms of draws, so they would have to start before the depth pass, which is 0.66 ms long. With `LARP_PC_UPSCALE_BESIDE=1` these lists are in the batch that already lies beside FSR. Reasoned, not measured.
- **CORRECTION, light cache:** it is **1.66 ms** in 58 jobs, not 4.5 as the entry of 16:40 has it: that was the stretches it lies in, with the probes and rays between. 1.28 ms of it need results from list 27 on of their own frame (allocation, shader bins, shadows). At most 0.38 ms are free, and that is too high: the jobs' arguments made by the card are not all tracked.
- Draws with nothing of FSR beside them: about 4.9 ms (surfaces from the second batch on, shadows). No compute of the frame's own was found for them above 0.4 ms.
- **Next:** v8n in the game; then the 28 winning shader forms (cheaper work, not better packing).

## 2026-12-29 16:34 - CORRECTION: the 28 winning forms are not a next step
- The entries of 16:3x name them as next. They were timed and flown already (above, "Round two" and 03:20): -0.115 ms at best in the bench, no gain to be seen in six short starts (33.1 against 33.2 fps). No folder made for them now. Only the cure of 1d434307 (16 bytes a thread) is still open, and it is small.

## 2026-12-29 16:58 - Played 4.5 minutes, but it was v8m (the default), not v8n
- `logs\v8-manual-20261229-165329.log`: the program in the folder is F3E3B8DE (v8m). **v8n has still not run in the game.** No error, card not lost, nothing in Windows' logs.
- Card in play 150 to 158 W at 96 to 98% load, 2.2 GHz (30 s means, 16:55 to 16:58); CPU package 137 to 151 W with turbo on. Real fps not in this log. The laps' 182 to 187 W are at a fixed 2.30 GHz CPU on another route: not to be compared.
- The log has nothing after 16:54:38 (loading), so nothing can be said about stutters.
- 17:00: the owner played that one at 1440p output and goes on at 4K. `manual.ps1` now starts v8n by default for this test (before: `cache\manual-default-v8m.ps1`).

## 2026-12-29 19:10 - The first long session on v8n (1 h 45 min at 4K, game still open when read), and the frame's order looked at again
- **Session** (`logs\v8-manual-20261229-165940.log`, 16:59 to 18:45): no error, card not lost. One picture stood still after loading: 207 ms at 18:42:05, cause not named by the log (31.9 ms of it handing the picture over). User: "almost no stutters", 1% and 0.1% lows much better.
- **Card at 90% load and more** (701 readings of 5 s): median 177 W (5%: 162, 95%: 188, most 195), 2.2 GHz, 81 C hot spot; CPU 113 W, busiest thread 44%. Paused (18:04 to 18:19): 84 W, 28% load.
- **Watts and queues:** over all busy readings the watts rise with the graphics queue's load (64%: 150 W, 95%: 190 W). With the card full (97%+, 415 readings) only 3 W per 10% (r 0.48). So more must run at the same time; closing gaps alone will not give 200 W.
- **Seven pipelines had no finished program** and drew nothing (17:34, 17:47, five at 18:45): pixel fd72236761f3cfd9 5b216525aaca3630 b936fe3005769b64 5d66f02acb6272e6 535d95cf750932c6, mesh 70b590483d3bb54b dc558575abd66af2. None is in `shaders-v2` or `shaders-v7`: they must be captured first.
- **Frame pacing was switched off in the game's menu** between 17:00 and 17:34 and stays off in settings.ini.
- **CORRECTION to the tables of 15:00 to 16:40:** `collide.py` skipped the slots written as `n` (named by number alone: 980 compute commands, 3,737 in all). Now read, and whether they are written comes from the programs themselves (`slots_written.py`, dxc: 1,002 entries, 41 not traced and taken as written). chain2's sum is the same (1.44 ms); frame N's lighting beside N+1's first lists clashes in 43 surfaces (was 39), 8 written by both (was 5). The verdict there stands: no. `early.py` and `cache_apart.py` were not run again.
- **How short the frame could be** (`critical.py`): 22.9 ms of draws and compute one after another; longest true chain 16.9 ms, 14.6 with a copy of all that is overwritten. A bound, not a plan: small jobs side by side gained nothing on 12/29.
- **FOUND: the shadow maps stand before a small list they have nothing to do with.** Order now: surfaces, shadow maps (4 lists, 1.8 ms of draws, nothing beside them), decals/weather/water on the surfaces (0.7 ms, of it 0.2 draws), lighting. That small list, not the shadows, holds back the lighting. With it before the shadow maps, **1.5 ms of the lighting (all of list 36, list 37 up to `CS_ComputeMinMax`) needs nothing of them and could lie beside them on a compute queue.** Same frame, no copies, nothing a frame old. Three written frames of three (`cut_at.py`, `why.py`; one shares a 4 KiB page, not bytes). All three are from the test place by day.
- **Expected:** 0.6 to 1.0 ms of about 29 (FSR's overlap absorbed 70% of what lay beside it, less the way between queues). An estimate, not measured.
- **Outside sources:** AMD names shadow and depth drawing as compute's best partners, surfaces with many outputs as poor ones, small dispatches better on the graphics queue. Xenia and shadPS4 run the console's queues on ONE host queue in the console's order: nothing to take from them for overlap; they batch waits, drop needless ones, and keep reading back off.

## 2026-12-29 19:26 - Shadow maps beside the first of the lighting (`LARP_PC_SHADOWS_BESIDE=1`, off by default): written, not flown
- **Commit af66e741** on `work/bogdy-ports` (local). New `render/order.rs`; `submit.rs` holds the shadow maps back (at most 4 ms, the engine's lists come about 24 ms before the card gets to them), lets the list that finishes the surfaces overtake them, starts the lighting on the queue beside and then the shadow maps; what comes behind waits for both. `recorder.rs` tells the lists apart by their programs.
- **Order now:** surfaces, [decal counts, a word, decals/weather/water], then side by side [4 shadow map lists + puddles' map + particles' shadows] and [lighting: list 36 and 37 as far as its first copy, 38 dispatches].
- **What may overtake or run beside is proven only for what was looked at:** 34 lighting programs by hash, anything else ends it; an unknown list puts the engine's order back at once.
- **Proof** (`swap2.py`, three written frames, byte-exact): no byte and no texture in common, with arguments the card reads, copies by their real buffers (`f-n-buffers.txt`; the list prints the engine's objects, not addresses), and addresses without a size taken to the end of their buffer. The particles' shadows are tested against the shadow maps, so they stay behind them in a list of their own.
- **Hole:** all three frames are by day at the test place. Night, rain and rooms: `shade-fly.ps1 -Track lap-night`, then `shade_check.py` on the new frames.
- **Ready:** build23 (quick, being compiled on the last two cores), `shade-fly.ps1`, `shade_check.py`, `shade-turns.ps1`, `shade-drive.ps1`. Two new tests with the card in `submit_tests.rs`, not run (the game is open).
- 19:27: build23 = 03e69327 (quick build of af66e741) is there; the test without the card passes. Card tests and flights wait for the owner's yes and a closed game.

## 2026-12-29 19:36 - The missing shaders are found: the renderer had kept them itself
- `met.rs` writes programs the pack does not have into `runners\hustler\run\own\cache\pipelines\pc\programs-wanted.bin` (last written 18:45, the minute the last five went missing): 15 programs. All 15 translate with v7k's settings (`make-pack --card rdna2 --without depth_of_field,vignette`, `LARP_AMD_FAST_FP=1 LARP_KILLS_GO_ON=all`): `victory-cache\missing\small.pack`, 21 rows, 149 KB.
- **What they are:** PS_Decal_Dynamic_EntityMask with its mesh program, PS_WaterClip, three MSNC_VS_TransformSkinD_PositionOnly (characters in depth passes), and a blur with a mask (PS_BlurMask, PS_Downsample, PS_UpsampleWithMask, PS_TexturedUnlit, with VS_Fullscreen and MS_VS_TransformUnlit). The four of 12/28 are among them.
- `victory-cache\missing\add_programs.py` adds them to a NEW pack `bin\direct\v8o.pack` (checked byte for byte); v7k.pack stays. To run when the game is closed: 892 MB to the disk it streams from. Then the play script has to name the new pack.
- **To do after each longer session:** look at that file for new ones.
- 20:06: full build v8o-untested (fat LTO of af66e741) started on the last two cores; the name says it: not to be played before the tests.
- 20:19: v8o-untested.exe built: 7A5E886B, flight folder full-v8o ready. Waiting for the game to be closed.

## 2026-12-29 20:46 - Shadow maps beside the lighting: flown by day and by night, right in both; two mistakes of mine found on the way
- **Session closed at 20:22** (3 h 22 min, v8n): no error of the renderer. Windows: three corrected memory errors (19:04, 19:58, 20:00). One more missing program at 20:05 (PS_DeferredPedTextured_AlphaClip_Decal_Tint). `bin\direct\v8o.pack` written with all 16 (23 rows; every old program byte for byte the same).
- **Card tests:** 16 of `submit`, 24 of `recorder` with the switch off and on: all pass.
- **First flight (af66e741):** never beside: the marker of the finishing list was the engine's list, which changes within the segment. Second: beside, but **the shadows of what light goes through (glass, particles) would have been wiped**: their clear was cut from their draws and came last. Found by `same_data.py`: for every read of a written-down frame, is the last writer the same command as in the engine's order? The older check (`swap2.py`) had missed it. Use it for every change of order from now on.
- **Night** has a shadow map for each lamp without a culling program of its own: told now by a depth without a stencil and nothing else in the list.
- **Now (build23, 20:40):** day 3,117 of 3,156 frames beside, night 1,999 of 2,050; written-down frames: 11,996 and 9,639 commands, **0 reads with another writer**, nothing shared with the lighting beside them.
- **20:59, standing by turns (stand3s, build23 of 20:40), two flights:** the frame takes **-0.18 ms (+-0.057)** and **-0.23 ms (+-0.055)** on against off (32 and 36 triples, frames of about 21 ms by turns_read's count); beside in 98-99% of frames; no error. **Far less than the 0.6-1.0 ms I had estimated:** draws +0.13/+0.17 and compute +0.30/+0.44 ms, so both sides are slowed by sharing the card. Pictures (second flight): off against on differs as same against same; seen by eye: only palms, clouds, cars and the drawbridge move.
- The first flight's pictures were of the main screen (the owner's desktop; deleted): `scripts\improve\shots.ps1` now takes the screen the game's window is on.
- **21:10, driving (lap-day, quick build, 3 laps each, order o s s o o s):** off 34.2 fps / 29.1 / 26.6, on **34.6 / 30.0 / 28.3** (fps / 1% / 0.1% low); longest 38 -> 35 ms; processor 360 -> 361 ms a frame, 95 -> 95 W, busiest thread 67% both; card **186 -> 188 W**. Every lap with it was faster than every lap without (34.5-34.6 against 34.2-34.3). The clock was not held (2.25-2.30 GHz, 7.7% apart between laps; lower on the side that won). Kept.
- 21:20: full build v8o: 9193369A of 665721be; v8o.pack: all 27857 rows, every finished program reads. Flying v8o-check.ps1 (long drive, then 6 laps against v8n).
- 21:20: the owner asked for v8o in manual.ps1 before the long drive: it is the default now (new pack, LARP_PC_SHADOWS_BESIDE=1); back with -Exe v8n.exe (old pack, off). v8o-check.ps1 NOT flown.

