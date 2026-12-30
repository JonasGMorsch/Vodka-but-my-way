# Every tool, by folder

Made by a script from the first line of each tool. Read [README.md](README.md) first: it says which ones to begin with. They were written on one PC, for one question at a time, and not all still work with today's logs. *For one run* lists what was made for a single test or says nothing about itself: kept because the way it was done may help.

## tools/frame (78)

| tool | what it does |
|---|---|
| `after35.py` | Which compute behind the shadow maps does not hang on them (directly or through others), so it could run beside them on a compute queue. |
| `asleep-places.ps1` | 12/29: reflections' empty programs sent (1: watched only) against left out (2), three places, with shots |
| `batches.py` | Compute between graphics: waits as they are, and if independent work shared them. usage: batches.py &lt;list> &lt;log> |
| `beside_shadows.py` | Which compute behind the shadow maps does not hang on them (directly or through others), so it could run beside them on a compute queue. |
| `browser-fly.ps1` | 12/30: another program takes 3 GB of the card while the game flies, twice for a minute, as a browser would (hold-card). One drive of four laps (laps4), v9d; stops inside against outside. -Show starts nothing. |
| `build24.sh` | 12/29: tests of the renderer's frame counting, then the quick build (last two cores) into build24 |
| `cache_apart.py` | The light cache (CS_IrradianceCache_*, CS_Primary_*) of frame N on a queue of its own: what it needs from its frame, who needs it, and what it shares with |
| `cache_early.py` | The light cache job by job, in the order it ran: its time, the latest thing of its own frame it needs (outside the cache), and what else of the frame from list 27 on it reads. |
| `camera-fly.ps1` | 12/30: the camera of each picture, nine scenes, LARP_PC_STEPS off and on. -Show starts nothing. |
| `cars-fly.ps1` | 12/30: grain on cars while the camera moves slowly and low (cars3d, noon, sun), with the USER'S OWN settings.ini (copied, never changed). Sets: play, nofg (no generated pictures), nofsr (the title's own upscaler). Pictures without losses into -To (not on D:). |
| `chain2.py` | The frame as a chain of what needs what, in the order the lists RAN. For each longer piece of compute: how early it could begin, when it is first needed, and |
| `chains.py` | Whole stretches of compute that hang on nothing near and are needed late. usage: chains.py &lt;list> &lt;log> |
| `check114.ps1` | 12/30, the owner: "we need to be sure 1.1.4 is actually good, graphic fixes, less crashes and so on". Nobody at the PC. -Show starts nothing. Each loop in a process of its own (the lock). 1. fork against fork + 1.1.4, 4 starts, by turns 2. the same lap of each... |
| `clash2.py` | The end of one frame against the next frame's first lists, in the order they RAN (first line of the file). |
| `clash3.py` | If frame N's lighting (from its list &lt;from> on) ran beside frame N+1's first batch (lists 0..&lt;to>): every surface and buffer both touch, N's side read or written. |
| `collide.py` | Which commands of a written-down frame share bytes or a texture, by address and size, what the card reads as arguments included. Used by most tools here. usage: collide.py &lt;f-n-list.txt> |
| `critical.py` | How short the frame could be. usage: critical.py &lt;list> &lt;victory.log> |
| `cut_at.py` | The shadow maps moved behind the small list of surfaces: finds both by what they do, in any written frame. usage: cut_at.py &lt;list> &lt;log> |
| `drop.py` | Jobs stay in order; a wait goes when nothing since the last kept one shares anything with what follows. usage: drop.py &lt;list> &lt;log> |
| `drop2.py` | Which kinds of needless waits hold the time. Rules: A = only 'Nothing' with nothing but Home>Written (first uses); B = A and 'Nothing' of any layouts; C = all kinds. In order. |
| `early.py` | The frame's first lists, stretch by stretch: compute that needs nothing drawn before it in this frame, its time, and the first draw or job on the graphics queue that needs it. |
| `fgprio-fly.ps1` | 12/30: XeSS' queue at a high rank (as played) against a normal one (LARP_XEFG_QUEUE_PRIORITY=normal), v9g, lap-day, by turns. -Show starts nothing. |
| `fly_check.sh` | one flight with frames written down, then what matters of it. usage: fly_check.sh &lt;build> &lt;track> &lt;out> |
| `fresh-all-turns.ps1` | 12/29: every first use that waits for nothing (5 shaders, 14 targets, 15 depth, 25 copied into) and the engine's waits as it says them, against neither |
| `fresh-turns.ps1` | 12/29: first uses that wait for nothing (LARP_PC_FRESH: a bit for each of the engine's states; 32 = written by shaders), by turns; the counts of all states go to the log |
| `full-card.ps1` | 12/30: the long stops of play: nine scenes with a full card (LARP_PC_HOLD_MIB=1800: 13.0 -> about 14.8 of 14.2 GB, as in play); v9c with the memory in the line of a stop. keep = LARP_PC_SPARES_WHEN_SHORT=1. -Show starts nothing. |
| `hog-fly.ps1` | 12/30: the long stops when another program takes the card's memory: asis against first (LARP_PC_FILES_GO_FIRST=1), a b b a, two laps each start, v9e. -Show starts nothing. |
| `hog-watch.ps1` | 12/30: beside a flight: in every lap, 20 s after it began, another program takes 3 GB of the card for 35 s. Writes holds.txt into the run's folder (seconds of the day, UTC). Ends when -Until is gone. |
| `known.ps1` | threads with known waits: planner works 4 ms, wakes worker (6 ms), which wakes planner; a bystander works beside; every round ends with a 5 ms timer |
| `late-fly.ps1` | 12/29: does the late start of the game's tick (LARP_PC_LATE, build24) make the input younger, and what does it cost? Native renderer with the switches of switches.json, 4K, XeSS 2x (the flights' settings.ini has it), pacing off, on, and on with the late start.... |
| `lists-fly.ps1` | 12/29: when each list was begun, closed, handed in, and ran (L lines), and each frame's marks; standing flight over three places |
| `lists_ahead.py` | Is the next frame's work at the card when the upscaling runs? L frame queue begun closed handed from to first last thread (us). |
| `live-turns.ps1` | 12/29: turns a live switch on and off while a flight stands still. .\live-turns.ps1 -Switch LARP_PC_EXACT_WAITS [-Values 0,1] [-Seconds 6] [-Track stand3s] [-Shots] |
| `liveab.py` | A/B in the running test game by live switches, standing still. usage: liveab.py &lt;seconds a turn> &lt;rounds> "A lines" "B lines" (lines: NAME=n,NAME=n; - for none) |
| `long-fly.ps1` | 12/30: the long drive (7 laps, info log) of one build. -Name v9g [-More "LARP_X=1"] [-Track laps]. -Show starts nothing. |
| `long-vmain2.ps1` | 12/30: the long drive with pictures, the fork WITHOUT 1.1.4: are the black things at 126 s and the bare city at 246 s its own? |
| `lowgi-fly.ps1` | 12/30: the light's memory at low global illumination (low_gi_fix.py): was = as played, mark = the light 40 times as bright where the level is Low, fix. v9g. -Pics was,mark,fix: stand3d, bursts of 8. Otherwise the scenes, was fix fix was. |
| `movable.py` | Which compute of a frame could run beside its geometry: by what each command reads and writes. usage: movable.py &lt;list> &lt;victory.log> |
| `moving-fly.ps1` | 12/30: "Ray-traced moving shadows" (rt_dynamic_shadows) off and on, v9g. It is a line of the settings file, not a variable: written into the flights' own copy before each start and put back at the end. -Pics: stand3d (16 h, sun), bursts of 8. Otherwise the sce... |
| `night-fly.ps1` | 12/30: 1. v8r with our probe rays and with PengVIn's shape of them, the card timed by program; 2. the fork with 1.1.4 against the fork. -Show starts nothing. |
| `pair.py` | Frame 1's last lists against frame 2's first ones: every step of the tail, and what crosses. |
| `pan-fly.ps1` | 12/30: grain while the camera moves: pan3d (slow pans at three places, by day), pictures without losses into -To (not on D:). Sets: base = as played, refl = full-detail reflections, nofg = without generated pictures. v9g. |
| `peng-fly.ps1` | 12/30: v9h with our programs (bin\direct\wide-nospill) against the folder with PengVIn's forms in it, the card timed by program, lap-day, by turns. -Show starts nothing. -Fps: without the timing, for fps. |
| `pengpics-fly.ps1` | 12/30: standing pictures without losses of three places by day (stand3d) and by night (stand3n), v9h with our programs and with PengVIn's forms, the owner's settings as cars-fly.ps1 has them. Into -To (not on D:). |
| `perlist.py` | A written-down frame list by list: what is in it and its time on the card. usage: perlist.py &lt;list> &lt;victory.log> |
| `pixels-drive.ps1` | 12/29: driving laps, joined draws with the usual pixel programs (before) against those with their rows (rows); reflections' empty programs left out in both |
| `pixels-turns.ps1` | 12/29: draws joined whatever the pixel program's values are (1) against runs that end where those change (0), by turns |
| `press.ps1` | press.ps1 -Keys "ESC,RIGHT" -Shot name : brings the test game's window to the front, presses keys by scan code (each 90 ms), takes a picture |
| `ram-flights.ps1` | 12/28, about 30 minutes with nobody at the PC. 1: the trace in the game, and how much of the 6 GB block direct drawing writes. 2: direct drawing with and without the block. 3: the older renderer as a tester gets it (no switches), 2 GB of unpacked files against... |
| `reflect-fly.ps1` | 12/30: reflections traced on the full grid (LARP_FULL_REFLECTIONS=1, new in 1.1.4) against the half one the title has below Ultra. v9f. Numbers: scenes, a b b a. -Pics: one start each on a street at night, standing, bursts of 8 pictures. -Show starts nothing. |
| `results-fly.ps1` | 12/29: the runs behind the chart and tables of the fork's RESULTS.md. About 55 minutes, nobody at the PC. -Show starts nothing. 1. v8o, a long drive (7 laps in one start) with info logs and pictures: errors, pauses, lost card 2. the official 1.1.3 with its own... |
| `results114-fly.ps1` | 12/30: numbers for the fork's page: the official 1.1.4 as downloaded (its own settings, the same picture settings), then both renderers of v9h by turns. lap-day, 2.30 GHz. |
| `same_data.py` | A frame written down in the new order: does every read find what the same command wrote as in the engine's order? (Bytes and textures.) usage: same_data.py &lt;f-n-list.txt> |
| `scale-drive.ps1` | 12/29: driving laps, FSR on its own queue beside the next frame's first draws against as it was |
| `scale-turns.ps1` | 12/29: FSR on its own queue beside the next frame's first draws (LARP_PC_UPSCALE_BESIDE), by turns |
| `seq.py` | The lists of a written-down frame in the order they RAN, with their first and last commands (c: on the compute queue). usage: seq.py &lt;f-n-list.txt> &lt;from> &lt;to> |
| `shade-drive.ps1` | 12/29: driving laps, shadow maps beside the lighting against as it was; FSR beside the next frame in both |
| `shade-fly.ps1` | 12/29: one flight with shadow maps beside the lighting; two frames written down while it flies (shade_check.py reads them). -Track pics3 \| lap-night ... |
| `shade-turns.ps1` | 12/29: shadow maps beside the lighting (LARP_PC_SHADOWS_BESIDE), by turns, standing; FSR beside the next frame in both |
| `shade_check.py` | A frame written down with LARP_PC_SHADOWS_BESIDE=1: did the lists run in the new order, and does anything that ran out of the engine's order, or beside something, share |
| `shots-window.ps1` | Pictures of the screen the game is on every few seconds while the game runs, to compare by eye. Start it in a second window beside loop.ps1; never during a run whose numbers count. .\shots.ps1 -Out &lt;folder> [-Every 4] [-Skip 60] [-Max 14] [-Burst 6] Burst: so ... |
| `shots_pair.py` | Screenshots of a turns flight, off against on. usage: shots_pair.py &lt;live log> &lt;out.png> |
| `show-v8t.ps1` | 12/30: v8t (fat LTO) with LARP_PC_STEPS=1 for the owner's eyes: nine hard scenes, then the long drive (also its 3+ minutes before it becomes the normal build). -Show starts nothing. |
| `slots_written.py` | Which entries a compute program names by number and may WRITE, from the program itself. usage: slots_written.py &lt;list> -> slots-written.txt (hash: w&lt;entry>.. r&lt;entry>.. ?=not traced) |
| `spills.sh` | registers and spills of all programs of the pack, one process: spills.sh compute\|graphics [threads] |
| `steps-fly.ps1` | 12/30: LARP_PC_STEPS off and on, nine hard scenes, with the recorder. By turns: off on on off (a warm-up lap before each). -Show starts nothing. |
| `swap.py` | May the block of lists S run behind the lists M (which follow it), and beside the first part of the compute behind M? Byte-exact, with arguments the card reads. |
| `ticks-fly.ps1` | 12/30: the owner sees stutters where the graph is flat: the title's ticks against the pictures, nine hard scenes, two settings of the pacing. -Show starts nothing. |
| `turns_check.sh` | standing flight by turns, then its times and pictures. usage: turns_check.sh &lt;build> |
| `twolanes.py` | The frame dealt onto two queues: G (draws in their order, and compute) and A (compute only). usage: twolanes.py &lt;list> &lt;log> [raw] |
| `usual114-fly.ps1` | 12/30: 1.1.4 with the usual (translating) renderer: v9h, its own shaders/replace; the first start compiles. Needed before 1.1.4 goes online. -Show starts nothing. |
| `v8m-check.ps1` | 12/29: the play builds against each other with the play pack (v8l as it is played, v8m with pixel rows and reflections' empty programs left out), then one long flight with shots |
| `v8m-long.ps1` | 12/29: the play builds against each other with the play pack (v8l as it is played, v8m with pixel rows and reflections' empty programs left out), then one long flight with shots |
| `v8n-check.ps1` | 12/29: v8n (FSR beside the next frame) against v8m as they are played, then one long flight with shots |
| `v8o-check.ps1` | 12/29: v8o (shadow maps beside the lighting, pack with the missing programs) against v8n as they are played, after one long drive (7 laps in one start) with info logs and shots |
| `v9-fly.ps1` | 12/30: the play version on 1.1.4 (v9a) against the same with two fixes of 1.1.4's native renderer (v9b: heaps, mappings), nine hard scenes. -Show starts nothing. |
| `virage100-fly.ps1` | 12/30: the first flight with VIrage 1.0.0: v9d (records the camera behind the place VIrage needs), same route (scenes) as camera\off.csv with 0.7.3. Own work folder; the loop of prs\fixes. -Show starts nothing. |
| `why.py` | Why one list of a written-down frame has to wait for another: the bytes and textures they share. usage: why.py &lt;list> &lt;first> &lt;second> |

## tools/frame, for one run (71)

`asleep-drive.ps1`, `asleep-turns.ps1`, `asleep_check.py`, `batch.py`, `beat.ps1`, `block-test.ps1`, `build-all.sh`, `clash.py`, `cmp.ps1`, `collide-before-n.py`, `copies-build.sh`, `cores.ps1`, `cost.ps1`, `end.py`, `first_lists.py`, `forms-fly.ps1`, `fsr-fly.ps1`, `full-check.ps1`, `full-laps.ps1`, `join-turns.ps1`, `kill.ps1`, `last.ps1`, `later-turns.ps1`, `list-fly.ps1`, `list-fly2.ps1`, `mesh-fly.ps1`, `mlist.py`, `once.ps1`, `path-flight.ps1`, `play1.ps1`, `play2.ps1`, `play3.ps1`, `play4.ps1`, `play6.ps1`, `play7.ps1`, `play8.ps1`, `ports-check.sh`, `ports-tests.sh`, `pos.py`, `prove.ps1`, `prove2.ps1`, `px.cs`, `px6.cs`, `px7.cs`, `px8.cs`, `ram-flights2.ps1`, `readedit.ps1`, `readtime.ps1`, `skip-turns.ps1`, `sw.py`, `swap2.py`, `swap2_b1024.py`, `swap2_b4096.py`, `swap2_b65536.py`, `swap_b1024.py`, `swap_b4096.py`, `swap_b65536.py`, `symtest.ps1`, `thr.ps1`, `two-fly.ps1`, `v114-fly.ps1`, `v8i-fly.ps1`, `v8l-check.ps1`, `v8l-trace.ps1`, `walk.ps1`, `where.ps1`, `who.ps1`, `who2.ps1`, `who3.ps1`, `who4.ps1`, `wires.sh`

## tools/measure (861)

| tool | what it does |
|---|---|
| `ab.py` | One traced drive with LARP_AB: each switch on against off, ms a frame of our functions and of the whole (12/26). |
| `ab2289_frames.py` | 2289 A/B on larp-2289a: fps from the log's 5 s lines and title frame times from the DXGI present traces, |
| `ab_hf.py` | 3859 heap-feed A/B (12/08, larp-hf, CPU-bound 848x480): per run, over the standing window (local times, |
| `ab_phases.py` | Summarize VICTORY_AB phase lines of a run, per scene band: PRISON (4000-7500 draws) and TRANSIT (20-3999 draws). |
| `ab_timed_close.ps1` | Waits for $Name's log to show the world (a 5 s line over 500 draws), keeps it $Seconds more, closes the game, waits for the launcher to save its log, then starts $Next (a .cmd) if given. Writes what it did to $Out. |
| `above.py` | 12/27: the callers above a function, as chains of the title's and our frames. usage: above.py &lt;pkl> &lt;fps> &lt;regex> [levels=6] [rows=25] |
| `add_cfg.py` | Adds test settings to bin\\ab_interleave.ps1, refusing names already taken. (12/24) |
| `after.sh` | 12/27: waits until a line in a file says so, then runs the rest. usage: bash after.sh &lt;file> &lt;regex> &lt;command...> |
| `after_flight.sh` | what a start of the loop left (12/30): bash after_flight.sh &lt;out file> [runs folder] |
| `after_v7dp.sh` | 12/27, once the full build v7dp is there: its pipelines, the flicker check of sorted draws (noon and night, one start), then full against quick build at 4K, one start each |
| `after_v7dp_1.sh` | 12/27, once the full build v7dp is there: its pipelines, the flicker check of sorted draws (noon and night, one start), then full against quick build at 4K, one start each |
| `apptest.sh` | Tests of the app itself, with the title's image so none skips (12/26). usage: apptest.sh [filters...] |
| `asm_top.py` | Hottest instructions of one of our functions with the code around them. (12/24) |
| `async_line.py` | 12/27: the title's own async compute: when its lists are ready, when handed over, when the card runs them, and what the graphics queue does in that time. |
| `async_places.py` | 12/27: with the title's own async compute: each list of its compute queue, when it runs against the graphics queue's frames (is the frame before still running?), and what it is. usage: async_places.py &lt;frames file> |
| `async_trace.sh` | 12/27: one start with the title's own async compute, traced: who holds the line? usage: async_trace.sh &lt;tag> &lt;setting> [laps=2] |
| `async_waits.py` | 12/27: the graphics queue's waits for an async queue: what the async side did in that time (ran, or had not begun), which list it was, and since when that one had been ready. |
| `atlassheet.py` | Bake-atlas dumps (guest10 / R330): per atlas resource, its LAST dumped picture (the final bake result) and |
| `auto_join.py` | 12/27: joins clashes where both sides only ADDED (nothing of the common start in between), with whole brackets. auto_join.py &lt;tree's hustler-pc> ; the rest is printed with its base text by show=1 |
| `awake_split.py` | Split a CARD_AWAKE=turns run's frame lines into keep-awake ON vs OFF: py awake_split.py runNN |
| `back.py` | 12/27: what a value of a program (dxc -dumpbin text) is made of. usage: back.py &lt;file.ll> &lt;%value> [depth] |
| `bakecmp.py` | Decoration-bake SOURCE state at bake time: guest (capture ops files, LIST_SLOTS = bake pixel shaders) |
| `bakeextract.py` | Pull the decoration-bake draws' slot lines out of a guest capture folder into one small file, |
| `bakesrc.py` | Decoration-bake sources (BC7 decoration textures etc.) at bake time, two bake-slot files compared |
| `bars_find.py` | Black bars above and below in pictures of a run (12/30; without the left quarter, where the performance panel covers them). usage: py -3.11 bars_find.py &lt;folder> [...] |
| `batch_gaps.py` | 12/27: pauses between neighbouring lists of the graphics queue: within one hand-over and between two, by whether the later was handed over in time. usage: batch_gaps.py &lt;frames file> |
| `bc1sheet.py` | BC1 bake results (guest12 / R331 `*.bc` raw blocks of 128x128 f71/f72 copy destinations): every DISTINCT |
| `bc1sheet_lib.py` | BC1 bake results (guest12 / R331 `*.bc` raw blocks of 128x128 f71/f72 copy destinations): every DISTINCT |
| `bc7lib.py` | Minimal BC7 decoder (stdlib), RGB out (alpha over a checker). decode(data, w, h) -> bytearray w*h*3. |
| `behind_game.py` | Runs a command at idle priority; while the game is open, it and all it starts stay on the last two cores (threads 32 to 35; 12/27, user: "you can use the latest 2 cores from now on"), else on all (12/26, user's wish). |
| `bench_forms.py` | 12/29: collects forms for the bench in the game (forms.rs): different ones only, numbered so that every fourth turn all programs run as the pack has them. |
| `bench_read.py` | 12/29: reads the bench of forms: each form's time against the pack's own in the turns next to it (the camera stands still, the world goes on). |
| `bench_two.py` | 12/29: round two: the winners of bench_read.py all at once against the pack, by turns (turn 0 the pack's, turn 1 the winners). |
| `big_jobs.py` | 12/27: every kind of job that runs long in ONE piece, by what the main thread would win if it were cut into as many as there are free workers. usage: big_jobs.py &lt;jobs.bin> [least us=200] |
| `bindbench.sh` | What standing a table's list costs, off the game, on the real device (12/26). usage: bindbench.sh [runs] Same words = same result. |
| `bindpair.sh` | The bench of a table's list, the committed code against the working tree, turn by turn (12/26: two builds run minutes apart differ by 3% alone). usage: bindpair.sh [rounds] Builds only what changed since the last call. |
| `bisect_1279_warm_low.ps1` | GPU-regression bisect, step 1: warm cache-bisect with VICTORY_SHADER_OPT=1279 (the pre-#162/#163/#164 setting, no MASK_RECIPES) at idle CPU priority, using the already-built community victory.exe. |
| `block_used.ps1` | 12/28: how much of the 6 GB block (LARP_LARGE_HEAP_MB) the running program ever wrote. The block begins as zeros, so a 64 KB slice with anything else in it was used. Reads only. Run it after the measured part: it reads the whole block (some seconds). usage: bl... |
| `blocked_by.py` | Where the named threads of ours sleep, by our function under the wait (12/25). usage: blocked_by.py &lt;rows> &lt;thread substring,...> &lt;pack> [&lt;pack> ...] |
| `borders.py` | 12/27: borders between stretches of draws into the same targets in a written-down frame: at the end of a list or within one, and what stands between. usage: borders.py &lt;list.txt> |
| `browser_read.py` | A flight with another program taking card memory (12/30): long frames while it had it against the rest. usage: py -3.11 -I browser_read.py &lt;run folder> &lt;seconds from>-&lt;seconds to> [...] --zero &lt;HH:MM:SS UTC of the start> |
| `budgets.py` | 12/28: what the engine has streamed in of each kind against its budget, of the running game (reading only). usage: budgets.py [times] [seconds between] |
| `build_bursts.py` | 12/27: how unevenly structures for rays are made, and what the geometry pass beside them pays. usage: build_bursts.py &lt;file of single frames>[,more] |
| `build_then_q53.sh` | 12/27: build, then one start: pictures in the lap that is not counted, then three settings by turns |
| `build_then_q54.sh` | 12/27: build, then one start: pictures in the lap that is not counted, then three settings by turns |
| `build_then_q55.sh` | 12/27: build, then one start: pictures in the lap that is not counted, then three settings by turns |
| `builds_early.py` | 12/27: which of a written-down frame's structures are made of buffers only the processor fills (bind bit 0x80: the card writes too). usage: builds_early.py &lt;sheet prefix> |
| `builds_need.py` | 12/27: from a written-down frame (listing with READS): who wrote last what each batch of the structures' builds reads, in front of it on the graphics queue. usage: builds_need.py &lt;list.txt> |
| `busy_thread.py` | 12/27: the busiest single thread (and the busiest logical processor) in short steps, as the overlay's 'busiest' shows it, and what that thread ran then. |
| `callers.py` | Who calls a function, for the time on the function itself and below it (12/26): ms a frame by chain of callers. usage: callers.py &lt;pack> &lt;fps> &lt;regex> [callers deep] [rows] [own] |
| `callers_of.py` | 12/27: who brings a module's time about: samples whose innermost frame lies in it, by the first frames outside. usage: callers_of.py &lt;pkl> &lt;fps> &lt;regex of the module> [levels=3] [rows=40] [from] [to] |
| `calls_to.py` | Direct calls and jumps to a title function. usage: calls_to.py &lt;image> &lt;rva> |
| `camera_read.py` | Does the camera move evenly for the eye? (12/30) usage: py -3.11 -I camera_read.py &lt;ticks file> [...] From LARP_PC_TICKS_FILE: how far the camera went from picture to picture, over the |
| `camera_still.py` | Where the camera of a flight stands still (12/30): only within the measured laps. usage: py -3.11 -I camera_still.py &lt;ticks file> &lt;run folder> Both tools: 0.7 (scenario.jsonl), 1.0 (run.json). |
| `card_by_system.py` | The card's time of a timed direct lap by the game's own systems (12/26). usage: card_by_system.py &lt;run> [last n reports=8] (needs shader-names.txt) |
| `card_compare.py` | The card's time by program, the older path (tac) beside direct drawing (ddc), over a whole lap (12/26). usage: card_compare.py &lt;run of tac> &lt;run of ddc> [rows=45] |
| `card_frame.py` | How the card spends a window (12/26). usage: card_frame.py &lt;dxg.gz> [A s] [B s] |
| `card_load.py` | Real fps and the card's load, clock and power over a drive, median from load.jsonl (12/25). usage: card_load.py &lt;run dir> [...] |
| `card_rank.py` | 12/29: the card's time by program over whole runs of the loop, dearest first, with registers from the driver's cache table if there is one. |
| `card_table.py` | 12/27: the card's work by kind in a drive, usual and slow stretches, with the programs' names. usage: card_table.py &lt;file of single frames> [kinds=26] |
| `card_waits.py` | Threads asleep until the card's driver has memory for them (12/26): MakeResident and the driver's own waits, by our function that asked. |
| `card_window.py` | The card in a time window (12/26): per queue what ran and when, long packets, and waits. usage: card_window.py &lt;dxg.gz> &lt;A s> &lt;B s> [least ms=1.5] |
| `carddiff.py` | Every item of the card-time line, averaged over the last 9 blocks, setting B minus setting A. |
| `cardsum.py` | Card times of a bench tag's drives, last 9 blocks: total, copy waits, idle kinds, copies already done. usage: py -3 -I cardsum.py &lt;tag> |
| `cbv_bar_build_low.ps1` | Builds revictory-community with VICTORY_SCRATCH_BAR into target-cbv (the running game holds target\release), at idle priority. |
| `census_read.py` | 12/29: which buffers are copied a frame, from CENSUS lines (LARP_PC_SENT_CENSUS=1) of a standing place. usage: census_read.py &lt;victory.log> &lt;frames between reports> |
| `chain_bcall.ps1` | guest13 then R332: BC bake-result dumps at every bake-copy size; GPU-free waits between. |
| `chain_census.ps1` | After chain_ab286b: build (census + AB_SHIFT in victory.exe), copies gate, then R294 stream census. |
| `chain_final.ps1` | After chain_more: R296 Series X, R299 Series X + PC FSR + FG x2 (each behind the copies gate). |
| `chain_fox.ps1` | Foxhound SOFT_VIEWS A/B (self-built foxhound tree, R194 env): run207 warm-up (copies, discard: cold driver/pipeline cache), then interleaved run208 off / run209 copies / run210 off / run211 copies. One victory.exe at a time; stops on device removal. |
| `chain_fox_bisect.ps1` | Bisect R216-R218 (foxhound own switches -> device removed ~frame 2140 in every run): R194 env + SOFT_VIEWS=copies (survived R209/R214) + ONE foxhound switch group per run. Fresh data dir per run; one victory.exe at a time. |
| `chain_fox_own.ps1` | Foxhound with its OWN switches (play-foxhound.ps1 -SeriesS -Dlss off -Fps 60): run216 fills the pipeline book, then `victory warm` (prep_fox_own.ps1), then run217 + run218 measured. Fresh data dir per run; one victory.exe at a time. |
| `chain_geo.ps1` | R304 mesh fix, R305 + PICKED_WRITES, R306 Series X no FG; each behind the copies gate. |
| `chain_jobs.py` | The jobs on the chain that decides the frame time: which ones, how long, how often (12/24). |
| `chain_jumps.py` | The one chain of work a frame hangs on, added up over a whole window (12/26): from a thread at B back to A through whoever woke each sleeper. |
| `chain_lists.py` | How the list workers' part of the chain behind each frame is made up (12/25). usage: chain_lists.py &lt;title image> &lt;pack> |
| `chain_map.py` | The one chain of work a frame hangs on, added up over a whole window (12/26): from a thread at B back to A through whoever woke each sleeper. |
| `chain_more.ps1` | After chain_next: build (copy census), then R297 PC FSR (UPSCALER=7), R298 copy census. |
| `chain_next.ps1` | After chain_census: R295 PC FSR, R296 Series X (each behind the copies gate). |
| `chain_total.py` | All waits of the main thread together (12/26): which jobs its chains are made of, ms a turn, with how long one run of each is and how many run a turn. |
| `chain_where.py` | The chain that decides the frame time, by whose code runs on it (12/25): title, ours (by function), Windows, driver. |
| `children.py` | What named functions spend directly and in what they call, on the list workers (12/25), ms a frame. usage: children.py &lt;pack> &lt;fps> &lt;function end> ... |
| `clockcheck.py` | Microcode + real CPU clock check (no game). Busy-loops N worker processes for 8 s and samples |
| `close-larp.ps1` | Closes a running larp cleanly: posts WM_SYSCOMMAND/SC_CLOSE to its window, the same command Alt+F4 makes. larp's window procedure ends the title on it (suspend routines, then exit). Used because the title swallows Alt+F4 on 1.2.4 builds. Falls back to nothing:... |
| `cmp_room.py` | Compare runs on transit + prison fps, texture queue waiting, and VRAM. |
| `cold_loads.py` | Our code by single instruction (12/26): how much of the time sits on few addresses, and the instruction just before each (the one waited for). |
| `cold_title.py` | The title's hottest single instructions, those waiting on a line shared with other threads first (12/26). usage: cold_title.py &lt;image> &lt;pack> &lt;fps> [rows] |
| `community_build_warm.sh` | Wait for victory.exe to exit, build the community branch, then warm its own cache with #121 on. |
| `community_build_warm_low.ps1` | Build the community branch and warm its own cache (#121 shader opt + #119 heap twin) at idle CPU priority while the game runs. Processes started from an idle-priority process inherit it. |
| `community_build_warm_play.ps1` | Build community, warm cache-community (OPT settings), then start the OPT launcher. |
| `compare_builds.ps1` | 12/27: Vodka Continued's main (8d539d40) and the original 0.9.2 (330ec304), each unchanged, by the recipe of our play build v7dp: fat LTO, one unit, native, NO profile. Run through lastcore.py while somebody plays (idle, last two cores). Nothing goes near the ... |
| `conf.py` | 12/27: clashes of a merge. conf.py show &lt;file> [n] \| conf.py size &lt;file>... \| conf.py take &lt;file> n=ours\|theirs\|both\|both-rev ... (HEAD = ours = first side) |
| `copies_still.py` | 12/29: what is copied a frame, by cause, from the reports of a run (LARP_PC_RENDER_EVERY=&lt;n>). usage: copies_still.py &lt;victory.log> &lt;frames between reports> [from-to report numbers] |
| `cost_map.py` | CPU of the game in a window of a trace, ms a real frame, by who spends it (12/26). usage: cost_map.py &lt;pack.pkl> &lt;A s> &lt;B s> &lt;real fps> [rows] |
| `cost_title.py` | The title's own code and the kernel's part in a window, ms a real frame (12/26). usage: cost_title.py &lt;pack.pkl> &lt;A s> &lt;B s> &lt;fps> [rows] |
| `cpu_drive.py` | Whole-drive CPU of the game from the start/end counters (12/26): cores busy, share of 36 threads, ms a real frame, busiest thread. usage: cpu_drive.py &lt;tag> |
| `cpu_peaks.py` | 12/26: who fills the processor in its short peaks. usage: cpu_peaks.py &lt;pack.pkl> [window ms=20] [share of logical cores that is a peak=0.8] |
| `cpu_split.py` | where a frame's CPU time goes: by module (own time), by thread, and the largest functions. usage: cpu_split.py &lt;pkl> &lt;fps> [top=45] |
| `critical_path.py` | Critical path (12/26): from a thread at time B back to A, through whoever woke each sleeper. Says what really held the frame. |
| `d3.py` | 12/27: shows what each side did to the common start: d3.py &lt;file> [numbers] |
| `defs.py` | Annotated diff of StdDefaults IntelSetup/Setup between two ROMs: py -I defs.py a.rom b.rom |
| `dev.sh` | 12/25: the development loop on all 36 threads. usage: bash dev.sh test [filter] \| hle [filter] \| build \| check |
| `dev_batch.sh` | 12/25: tests and quick build at once on all cores; only if both pass, the drives. usage: bash dev_batch.sh &lt;exe name> &lt;tag> &lt;trace settings or -> &lt;count setting or -> |
| `dev_drive.ps1` | 12/25: installs the quick build of dev.sh under its own name, then counting and trace drives of it, no hands. PowerShell 5.1. usage: dev_drive.ps1 -Exe larp-134-v7xx.exe -Tag tag [-Trace 'a,b'] [-Count c] (dev_batch.sh runs tests and build first) |
| `dis_title.py` | Disassembles the title around addresses, on instruction borders of the function they are in, with loops marked (12/23). |
| `disk_guard.sh` | 12/27 (the owner): D: never under 30 GB. Source it: . disk_guard.sh [GB this step may write = 6] Stops the caller if the step would go under; tells where work files go (RAMDIR if there is a RAM drive). |
| `dive_ab.sh` | dive_ab.sh &lt;row> &lt;name> [track] [skip] [max]: one run of a camera route with pictures every 2 s, and a sheet of them (12/27) |
| `dll_hot.py` | Hot addresses in one system dll within the game: ms per frame by address, with its disassembly. (12/24) |
| `dof_kept.py` | 12/29: the programs of the pack that leave depth of field (and the vignette) out, as the game has them. usage: dof_kept.py &lt;out dir> |
| `draw_fit.py` | 12/27: what a draw's time goes with (triangles, groups, pixels), by pass, from a listing with TICKS: least squares without negative shares; then what the dearest pixel programs cost a pixel. usage: draw_fit.py &lt;list.txt> |
| `draw_times.py` | 12/27: what each draw of a written-down frame costs with the card to itself (listing with TICKS, 10 ns each): by whether it is seen, by passes, by pixel programs. |
| `draws_cmp.py` | 12/29: drawing by kind of target, setting against setting, at the standing places of stand_cmp.py. usage: draws_cmp.py &lt;run>=&lt;setting> ... |
| `drawslots.py` | Slots of a draw: py -I drawslots.py &lt;ops.txt> &lt;substring of the draw line> [nth=1] |
| `drive.sh` | One untraced drive, ending with the line DRIVE END. usage: drive.sh &lt;setting> &lt;tag> [track] |
| `drive_shots.ps1` | Screen grabs of a drive every $Every s, counted from the first moment the game's window is up (12/24). Not for fps numbers. usage: drive_shots.ps1 -Out &lt;folder> [-Every 4] [-Skip 60] [-Max 14] [-Burst 6: pictures in a row each time, for motion] start it beside... |
| `driver_by_call.py` | time in the graphics driver and D3D12 (own time of their modules, and of what they call) by the last function of ours above it. usage: driver_by_call.py &lt;pkl> &lt;fps> [rows=25] |
| `driver_split.py` | CPU spent inside the graphics driver and D3D12, by the function of ours (or the title's) that called, from a stack dump. (12/24) |
| `drv.py` | 12/27: time in the driver and in D3D12 by the first of OUR functions above it, and the D3D entry right below. usage: drv.py &lt;pkl> &lt;fps> |
| `dslat.py` | DirectStorage latency over a run, from VICTORY_DSTORAGE_LOG (dsNNN.tsv) + runNNN.err (fps, draws). |
| `dump_ab2289.ps1` | Dumps the #2289 A/B CPU traces (runs 2 ON, 3 ON, 4 OFF) with symbols, 5 s window (5-10 s into each capture). |
| `dump_abhf.ps1` | Dumps the #3859 heap-feed A/B CPU traces (12/08, larp-hf) with symbols, 5 s window (5-10 s into each capture). |
| `dump_fn.py` | A title function's code from..to (rva). usage: dump_fn.py &lt;image> &lt;from> &lt;to> |
| `dump_trace.sh` | dump_trace.sh NAME: symbolized xperf dumper text of logs/NAME.etl -> logs/NAME.dump.txt |
| `dxasm.py` | 12/26: assembles DXIL text (dxc -dumpbin) into a container with IDxcAssembler (no validation signature needed for the driver's compiler). dxasm.py &lt;in.ll> &lt;out.dxil> |
| `dxg_dump.py` | The card's queue packets of a trace, all cores, straight to &lt;out.gz> (12/26). usage: dxg_dump.py &lt;x.etl> &lt;out-dxg.gz> [slices=24] |
| `dxil_live.py` | 12/28: how many values are alive at each place of a DXIL listing (dxc -dumpbin), and what they are at the fullest. usage: dxil_live.py &lt;file.ll> |
| `dxil_run.py` | 12/28: runs one group of a compute program (DXIL listing) thread by thread in Python, on made-up buffers, and says what it writes: to compare two forms of a program without a card. |
| `dxopt.py` | 12/29: runs passes of Microsoft's shader compiler over a finished DXIL program (IDxcOptimizer of dxcompiler.dll), assembles and signs it again. |
| `dxsim_set.py` | 12/26: dxsim with some constants given, so that a program goes past its first tests (with made-up ones it often leaves at once and 'the same' proves nothing). |
| `entry_cost.py` | Time each hot function of ours spends in its entry (up to its unwind table's prologue end + 24 bytes) and in returning (12/25). usage: entry_cost.py &lt;exe> &lt;fps> &lt;dump> |
| `even_pictures.py` | How evenly the shown pictures (generated ones too) come, for the last N runs or the runs named. even_pictures.py [-n N] [run ...] |
| `fenced.py` | What locked (shared) writes cost in our exe (12/25): samples on each lock/xchg instruction and the one after it (they skid), by source line. |
| `fg_buffer_sim.py` | Offline (12/23): how even would 2x frame generation be if finished frames were released on a steady beat? |
| `fill_cache.py` | 12/25: brings the PC to its usual state before a test: free memory filled with file cache by reading the game's files (reads only). |
| `find_stalls.py` | Which traces hold a frame over N ms (12/26). usage: find_stalls.py [ms] |
| `fix_there.py` | 12/26: is a fix of another project in our trees? By its added code lines. fix_there.py &lt;patch dir> &lt;tree>... (patches: &lt;hash>.patch) |
| `flag_xref.py` | 12/27: every instruction of the title that names a variable (rip-relative), with its function. usage: flag_xref.py &lt;image.dll> &lt;rva hex> [more] |
| `flight_recorder.ps1` | 12/28: flight recorder of the card's queues while somebody plays. Elevated. The last minute or so lies in RAM only; a file &lt;go> beside it has it written to disk. usage: flight_recorder.ps1 [-Minutes 60] [-Most 4] ends by itself, when the game ends, or when a f... |
| `fn.sh` | Disassembles functions of the title image by its exception table, leaf ones too (12/23). usage: fn.sh &lt;rva hex> [...] |
| `fn_cost.py` | Own and total cost of functions of ours in a pack, ms a real frame (12/26). |
| `fps_by_draws.py` | Frame time by draws per frame (equal-load comparison of runs). Joins each 'frame pacing' line with |
| `frame_line.py` | 12/27: one frame after the other as lines of packets: main queue against the queue of the structures' builds (and any other that ends its waits). usage: frame_line.py &lt;dxg.gz> [frames=6] [from frame=100] |
| `frame_order.py` | 12/27: a written-down frame (LARP_PC_RENDER_SHEET ...-list.txt) in the order the card runs it: each list with its kinds of calls, and where ray structures are built and read. usage: frame_order.py &lt;list.txt> |
| `frame_shape.py` | How the stages of a frame lie over each other (12/25): threads running at each tenth of the frame, by kind, frames laid from one of the |
| `frame_window_stats.py` | larp frame-line stats over a UTC window. usage: py -I frame_window_stats.py &lt;log> &lt;HH:MM:SS> &lt;HH:MM:SS> &lt;label> |
| `frames_by.py` | 12/27: from the file of single frames of a session: each lap's median frame, work of the graphics queue, pauses. Laps are cut by the live switch's times in the log. |
| `frames_lows.py` | Frame log (LARP_FRAME_CSV) analysis: per segment of equal settings (fg_each x fg_no_spin, split where |
| `freeze_window.py` | Who touches video or system memory, and who sleeps on a lock, in a window of a trace (12/25). usage: freeze_window.py &lt;pack> &lt;from s> &lt;to s> |
| `fsr_ab.sh` | 12/29: FSR's own programs against a folder of others, frame by frame in turns. usage: fsr_ab.sh &lt;folder> |
| `fsr_bake.py` | 12/29: FSR's programs with what never changes worked out beforehand: the slice (they run with one), and the weights they fetch (a table that is the same for good). |
| `fsr_eval.py` | 12/29: runs FSR's network programs once with what never changes known (the slice, the weights, every count), and writes down only what is left: no loops, no |
| `fsr_gather.py` | 12/29: FSR's first pass looks for the nearest of 3x3 places half a pixel apart in the small depth picture: 9 reads, but at 2 to 1 only four texels, a square. One gather |
| `fsr_isa.py` | 12/29: what the driver's compiler makes of FSR's programs. usage: fsr_isa.py &lt;folder of .dxil> &lt;out folder> (root signatures from fsr/own) |
| `fsr_passes.sh` | 12/29: times every pass of FSR off the game (6 s). usage: fsr_passes.sh [folder of &lt;hash>.dxil that run instead] [picture file] |
| `fsr_quant.py` | 12/29: the rounding between the steps of FSR's network in whole numbers. AMD's: to float, times a power of two, rounded to the nearest (a half to the even one), back, |
| `fsr_share.py` | 12/29: FSR's last pass makes four pixels at once, and each reads its 3x3 pixels of the small picture and takes their logarithms for itself: 36 texels, 9 to 16 of |
| `fsr_wave.py` | 12/29: an older program (shader model 6.4) as one of 6.6 that says how many threads a wave has. as a module: wave(text, 64) -> text |
| `full_against_quick.sh` | 12/27: full build v7dp against the quick build of the same source, 4K, one start each, the first lap of each not to be counted |
| `func_compare.py` | CPU ms per real frame by function (title and ours), run groups side by side, from prof_at_flight.ps1 captures. (12/23) |
| `func_top.py` | Hottest functions of one prof_at_flight dump, with their hottest instructions, ms per frame. (12/23) |
| `gap_b.py` | The second group's gaps while the first is full and queue 0 has a line (12/26): their length, what ends them, and one stretch in full. usage: gap_b.py &lt;jobs.bin> |
| `gap_chain.py` | 12/27: what fills the time between two recording waves: the chain of who woke whom, from the first pass of a wave back to the end of the one before, summed by thread and function. |
| `gap_whose.py` | 12/27: the main queue's gaps after its work was handed in: behind which other queue's packet it starts again, how long that packet ran, and by whom it was handed in; and how the gaps lie by frames. |
| `gate.py` | What opens each half of the frame (12/24). Finds where a group of threads starts working after an idle stretch and walks back through who woke whom. |
| `gen_fox.py` | Derive launch_fox.ps1 (foxhound build, self-built from @WORK@\\foxhound-src) from launch_r194.ps1. |
| `gen_fox_own.py` | launch_fox_own.ps1 = launch_fox.ps1 with foxhound's own play-foxhound.ps1 switch set (-SeriesS, -Dlss off, -Fps 60) |
| `gpu_drive.ps1` | 12/26: one drive with the GPU queue trace (5 s) of each setting. usage: gpu_drive.ps1 -Order li0 -Tag lig [-Track fast-drive-short] |
| `gpu_gaps.py` | Why each queue of the card stands still (12/26). usage: gpu_gaps.py &lt;…-dxg.gz (DxgKrnl lines of xperf -a dumper)> |
| `gpu_holes.py` | The longest holes of the card's main queue and what the CPU and the other queues do in them (12/26). |
| `gpu_join.py` | What joining submissions could save the card (12/26). usage: gpu_join.py &lt;...-dxg.gz> |
| `gpu_maps.py` | How long the card's main queue stands in cycles of wait and signal with no work between (memory being remapped), 12/26. usage: gpu_maps.py &lt;...-dxg.gz> [min hole ms=0.3] |
| `gpu_now.py` | The card's watts and clock in a sensors file of the loop, by 15 s (12/30). usage: py -3.11 -I gpu_now.py &lt;sensors csv> [...] |
| `gpu_power.py` | GPU power beside fps (12/25): median package W, 3D queue, clock and joules a frame while driving. usage: gpu_power.py &lt;label start> [...] (run anywhere) |
| `gpuq_cadence.py` | Is uneven frame generation the pacer's or the frame times'? (12/23) usage: py -3.11 -I gpuq_cadence.py &lt;dump> |
| `gpuq_flips.py` | What the present queue waits for before each flip (12/23). GPU trace text from ab_interleave.ps1 -GpuTrace. |
| `gpuq_idle.py` | How long the GPU has nothing to do (12/23). usage: py -3.11 -I gpuq_idle.py &lt;dump> |
| `gpuq_present_block.py` | How long the submitting thread sits inside XeSS-FG's Present (12/23). usage: py -3.11 -I gpuq_present_block.py &lt;dump> &lt;compute ctx suffix> &lt;order fence suffix> |
| `gpuq_window.py` | All packets of one GPU queue in a time window, one line per packet with submit/run/done (12/23). |
| `grain_move.py` | Grain in pictures without losses while the camera moves (12/30): what is finer than 5 pixels, in the places that are smooth when seen from afar. usage: py -3.11 grain_move.py &lt;folder> [set ...] &lt;folder>/&lt;set>/sNNN-K.png; pictures of one set are laid beside the... |
| `grain_read.py` | How much a standing picture changes from one picture to the next (12/30): grain and flicker. usage: py -3.11 grain_read.py &lt;folder> &lt;folder> Bursts sNNN-K.jpg from shots-window.ps1; only bursts in which the camera stands; the performance panel (left quarter) i... |
| `groups.py` | CPU of the whole game by thread family and of named parts of ours, ms a frame (12/26). usage: groups.py &lt;pack> &lt;fps> [regex=name ...] |
| `guard.py` | Runs one step and ends the moment it ends, or the moment something is wrong (12/26). No fixed waits. |
| `half_ballot.py` | 12/26: compute (and mesh) programs of a pack that ask a wave ballot and never read its second word, with a group over 32 threads and no WaveSize(32): in a wave of 64 the lanes 32-63 are never found. half_ballot.py &lt;pack> |
| `hand_or_not.py` | 12/26: V7's hand-written compute and pixel programs against the plain translation: registers and lanes. hand_or_not.py &lt;pack with them> &lt;pack without> &lt;timed log> &lt;out dir> |
| `handovers.py` | The jobs on the chain that decides the frame time: which ones, how long, how often (12/24). |
| `hang_chain.py` | The chain of work behind one hang (12/26): from the end of a frame back through who ran and who woke whom, as text. |
| `hang_look.sh` | 12/27: one lap; as soon as its log says &lt;word> and then no line for 5 s, every thread's stack goes to logs/hang-&lt;tag>.txt (cdb, not invasive). usage: hang_look.sh &lt;tag> &lt;row> "&lt;word>" |
| `hang_title.py` | 12/27: the threads of a stack file (hang_look.sh) that are in the title's or the runner's own code and not idle, as chains of title offsets. usage: hang_title.py &lt;hang-*.txt> |
| `hdrive.py` | One Hustler drive, watched (12/26): ends with the game, or at once on a failure line, a silent log or too long a run. Then prints its numbers. |
| `heap_masked.py` | 12/28: a program whose numbers for the heap are cut to 12 bits, for tests with made-up memory (the driver reads entries ahead of the question whether they are wanted). usage: heap_masked.py &lt;in.dxil> &lt;out.dxil> |
| `heavy_kinds.py` | 12/27: what the card does more of in frames with much WORK (not long because of pauses), against all steady frames; and what a usual frame is made of. usage: heavy_kinds.py &lt;file of single frames>[,more] [least share=2 %] |
| `held_up.py` | How long threads are held up under a function (12/25): asleep (by switch stacks) and running (by samples) with it anywhere on the stack. |
| `hog_read.py` | Flights with another program taking card memory in every lap (12/30, hog-fly.ps1): the 60 s from each hold on, by setting. usage: py -3.11 -I hog_read.py &lt;how many starts back> &lt;switch> |
| `holder.ps1` | 12/25: play settings, few drives: ps1 = the play build as manual.ps1 plays it, pur = v7ur the same way (first pur thrown away), then ONE trace of pur from 2 s before the start on. |
| `hole_blame.py` | What the sending thread does while the card has nothing (12/26): all holes of the main queue, the part before the next work was handed in. |
| `hole_inside.py` | What Windows and the card do in long holes of the game's main queue (12/26). usage: hole_inside.py &lt;...-dxg.gz> [least ms=8] [rows=6] |
| `holes_async.py` | 12/27: the main queue's long holes while the game's own async is on: which other queue's packet ended the hole, since when that one was with the card, and whether Intel's packet ended just before it. |
| `hook_bursts.py` | per 50 ms of a trace: ms spent under each of our hooks on one thread (or all), to see which swell when the camera starts. usage: hook_bursts.py &lt;pkl> &lt;tid\|all> &lt;from s> &lt;to s> &lt;regex of functions> |
| `hook_cost.py` | Inclusive CPU ms per game frame of each of our hooks on the game's threads (the outermost of our frames that the game |
| `hops.py` | 12/27: what a hand-over from job to job costs along the main thread's waits: jobs by length, gaps from put to start with a free worker, and who puts. usage: hops.py &lt;jobs.bin> |
| `hot_code.py` | Hot instructions by function, quickly (12/25): samples are put to functions by the image's own table (.pdata), only those are named. |
| `hot_in.py` | 12/27: the hottest addresses in one of the title's functions, with its code. usage: hot_in.py &lt;pkl> &lt;fps> &lt;first rva> &lt;last rva> [from s] [to s] |
| `hot_lines.py` | Hottest source lines of our exe on given threads kinds, from a `profile` samples text, resolved by llvm-symbolizer (env BASE = image base). (12/23) |
| `hot_lines_title.py` | Hottest source lines of our exe on given threads kinds, from a `profile` samples text, resolved by llvm-symbolizer (env BASE = image base). (12/23) |
| `hotstack.ps1` | Stack samples of the busiest victory.exe thread: waits $Delay s, finds the hottest thread over 2 s, then takes $N non-invasive cdb snapshots of its stack (each pauses the game ~0.3 s). Output: $Out. |
| `hunt8.py` | Looks for a fault in the picture (12/26): plays a COPY of the live save with V8's own manual.ps1 (12/27), takes pictures, closes the game. Never touches the save. |
| `hunt_4k.sh` | 12/26: runs that name the cause of the broken 4K picture, one after the other. ONLY while nobody plays. usage: hunt_4k.sh &lt;what>... |
| `hunt_pair.sh` | 12/26: the same scene with several packs. usage: hunt_pair.sh &lt;name>=&lt;pack> ... (extra hunt_picture options in OPT) |
| `hunt_picture.py` | Looks for a fault in the picture (12/26): plays a COPY of the live save with manual.ps1's own settings, takes pictures, closes the game. Never touches the save. |
| `hunt_shot.ps1` | 12/26: one picture of the main screen in its real pixels. usage: hunt_shot.ps1 -Out &lt;file.jpg> |
| `hustler_pace.py` | Numbers of a Hustler drive (run\\drive.ps1), worked out as pace.py does for V7. usage: py -3.11 -I hustler_pace.py &lt;name> [...] |
| `hwsum.py` | hwsum.py RUN [RUN...]: hardware use by scene band (transit 20-3999 draws, prison 4000-7500). Joins logs/runNN.usage (local wall clock, 10-15 s samples: per-pid GPU engines, shared/dedicated GB) and logs/runNN.threads.csv (seconds since start, per-thread CPU %)... |
| `idcheck.py` | Light intensity per id as 0x14004bd60 computes it, from a VICTORY_MEM_DUMP snapshot. |
| `idle.sh` | 12/26: runs a command at Idle priority. usage: bash idle.sh &lt;command...> |
| `idle_chain.py` | What the processor does while the card's main queue has nothing to do (12/26): for every hole the chain is walked back from the hand-in that ended it. |
| `idle_workers.py` | How long each group of workers is in no job while the main queue has a line (12/26): by queue-0 line length. usage: idle_workers.py &lt;jobs.bin> |
| `ifr.py` | Minimal HII IFR dumper: py -I ifr.py hii.bin > ifr.txt (one line per question: list, varstore name, offset, width, prompt, options/defaults) |
| `in_job.py` | What happens inside one of the title's jobs on its own thread (12/27): of the time from its samples, by the callee right below it, and by the innermost function; and where it sleeps. |
| `incl.py` | inclusive ms a frame of functions matching each pattern, with who calls the first match. usage: incl.py &lt;pkl> &lt;fps> &lt;regex,regex,...> [rows=8] |
| `incl_ours.py` | Inclusive CPU ms per game frame of every function of ours on our own threads, by thread kind. (12/23) |
| `inclusive.py` | Inclusive CPU by our functions, ms a frame, from a stack dump. (12/24) usage: py -3.11 -I inclusive.py &lt;dump> &lt;fps> &lt;rows> [only-under substring] |
| `inspect386.py` | Report: R386 overlap/LIVE texture lines and light log, each with its frame; R383 phone pngs. |
| `ipc_by_function.py` | 12/27: instructions per cycle and RAM misses of every function, the title's and ours, from pmc_sample.ps1's trace. |
| `ipi_runs.py` | Core interrupts (KiIpiProcessRequests) of each profiled drive: ms a frame, by second, and what other processes ran (12/24). |
| `ir_bins.py` | How much of the title's reverb responses matters: per file, partitions, and what share of (partition, 8 bins) blocks is needed |
| `jitter.py` | 12/27: how even drives are. jitter.py &lt;tag>... real = every second present of frames.csv (the game's own frames; generation 2x); shown = PresentMon, time between pictures on the screen. |
| `job_cases.py` | The late chain jobs one by one (12/26): what every worker did from the put to the begin. Sums by cause: a worker of that queue was in no job and yet none took |
| `job_free.py` | Chain jobs that stand in line while a worker that could take them is free (12/26). Workers by pool (the queue they take most from first). For each chain job in |
| `job_learn.py` | Would a rule learned live find the late jobs (12/25)? Learns from the last L turns which kinds are on the chain (hits against how often they run), then |
| `job_moved.py` | Did the jobs put up (LARP_JOB_ORDER) stand in line shorter (12/26)? The chain's jobs, moved or not: how many, time in line from put to begin, and how that time |
| `job_order.py` | What a better order of the title's queue could win (12/25): for each job on the chain behind the main thread's waits, its time in the queue split into |
| `job_path.py` | The chain of the title's jobs behind each wait of its main thread, from LARP_JOB_LOG (12/25). Back from the end of the wait: the job that ended it, when it |
| `job_prio.py` | Where the late jobs of the chain sit (12/25): lateness by queue and priority, and whether those that went first had the same priority or a higher one. |
| `job_width.py` | How many of the title's job workers run at once (12/25), and what runs when few do. usage: job_width.py &lt;title image> &lt;pack> |
| `join_chain.py` | What each long wait of the title's main thread waits for (12/25): from its end back through who woke whom to its beginning, the time by the job (function |
| `join_more.py` | 12/27: adds the forms of one .runs file to another. usage: join_more.py &lt;into.runs> &lt;from.runs> |
| `join_ms.py` | 12/27: the joined form of mesh programs: many draws in one call (RUN_LOG 12/27 04:35). A draw's own values stand in a row; a group finds its draw by its number. |
| `join_ps.py` | An older version that lost: use scripts/improve/direct/make-pack.ps1. Kept because other tools here load it. |
| `join_ps_try.py` | 12/27: what the joined form of the busiest pixel programs costs: both forms with their mesh programs through rga. usage: join_ps_try.py &lt;pack> &lt;list.txt> [pairs=12] |
| `jumps.py` | 12/28: frames of a run over a route of hard scene changes (work/scenes.toml, 5.5 s a place): what each change costs. usage: jumps.py &lt;run folder> [seconds a place] |
| `kern.py` | Time inside Windows and drivers: by the call of ours or the title's that asked, ms a frame (12/26). usage: kern.py &lt;pack> &lt;fps> [rows] |
| `kernel_split.py` | CPU in the kernel by who asked: first frame of ours or the title's, with the Windows entry used. (12/24) |
| `kernel_time.py` | Windows' own time by who asked for it, ms a frame, the tracing's own share apart (12/26). usage: kernel_time.py &lt;pack> &lt;fps> [rows] |
| `keyaudit.py` | Key audit: for every VICTORY_* key a launcher sets, where the code reads it and how. |
| `kfrom.py` | For samples of a thread group whose stack contains FUNC and whose leaf is in the kernel: the boundary frame |
| `kind_makers.py` | 12/29: where the title writes a small number into [reg+0xc] (the kind of an entry of the save queue), near its save code. usage: kind_makers.py &lt;from rva> &lt;to rva> &lt;number hex> [...] |
| `kinds_by_variant.py` | 12/27: the card's time by kind of work in the reports of a session's log, by what a live switch said. usage: kinds_by_variant.py &lt;log> &lt;switch> [kinds=18] |
| `labels_stuck.py` | 12/27: replays the queues from the renderer's record of waits and writes (labels-*.txt) and says which wait nobody answers. usage: labels_stuck.py &lt;file> |
| `lanewait.py` | Where one thread (default victory-submit) spends its off-CPU time, from an xperf dumper text |
| `lap_shots.ps1` | 12/28: pictures of a lap, counted from the moment it begins ("phase flight" in the loop's log), of the screen the game is on. usage: lap_shots.ps1 -Name &lt;i or g> -Out &lt;folder> [-At 5,15,...] |
| `lap_start_trace.sh` | 12/26: one lap with a trace of the camera's first movement (from ~3 s before the flight, 8 s). usage: bash lap_start_trace.sh &lt;setting> &lt;tag>; then unpacked, .etl deleted |
| `laps.py` | 12/26: laps that need nobody. Waits until the PC is free (no key or mouse for --idle seconds, no game, no compiler), drives one lap after the other, stops |
| `larp_build_watched.ps1` | Builds larp (release, profile as is) at idle priority with few jobs, and stops the build at the first new WHEA memory error (the PC hung on 12/07 12:30 during the R10 build after ~3900 corrected errors in 1 s, spread over all 64 GB). usage: powershell -File la... |
| `larp_cargo_watched.ps1` | One cargo command at idle priority with few jobs; stops at the first new WHEA memory error (see larp_build_watched.ps1). usage: powershell -File larp_cargo_watched.ps1 -Tag t -Cargo 'test -p larp-gpu' |
| `larp_split_check_watched.ps1` | For each split branch of PR #2837: cargo test --workspace, then cargo check --workspace --features diagnostics, at idle priority with few jobs; stops at the first new WHEA memory error (see larp_build_watched.ps1). usage: powershell -File larp_split_check_watc... |
| `last_reg.py` | 12/26: programs whose last register lies just over a step: what uses it? Disassembles pack-v7g binaries (idle). |
| `lastcore.py` | Runs a command at idle priority on the last core only (threads 34, 35). What it starts inherits both. No window, no shell. |
| `late_holes.py` | Holes of the game's main queue whose next work was handed in late: who hands in, and what that thread ran and waited for, chained to who woke it (12/26). |
| `late_holes_start.py` | Holes of the game's main queue whose next work was handed in late: who hands in, and what that thread ran and waited for, chained to who woke it (12/26). |
| `late_jobs.py` | 12/27: what a wait of the main thread ends with, and what ran all along it. usage: late_jobs.py &lt;jobs.bin> &lt;site hex> [us] |
| `late_list.py` | 12/27: the main queue runs dry until the processor hands over its next list: when, who hands it over, and what that thread did before (with critical_path.py from there). |
| `late_where.py` | 12/27: where along the lap the card runs dry for the processor's list. Frames of the file of single frames are put on the laps by adding up their lengths against frames.csv. |
| `late_window.sh` | 12/26: late_holes.py for a window of the trace. usage: bash late_window.sh &lt;trace> &lt;A s> &lt;B s> [least ms] [rows] |
| `launch_cur104.ps1` | cur104: CURRENT release binary (12/02 12:49) with the R104 banked env (env-vs-code split for phone screen + spikes + pops). Was old104: user visual check (vest INMATE + phone + faces) on the 11/29 00:06 R104 rev4 binary (6-9 fps era), its banked .bat env + own... |
| `launch_old104.ps1` | old104: user visual check (vest INMATE + phone + faces) on the 11/29 00:06 R104 rev4 binary (6-9 fps era), its banked .bat env + own cache. |
| `launch_old161.ps1` | old161: user visual check (vest INMATE + phone screen) on the 11/29 R161 ReBAR build, its own pack env/cache. R161 "18.8 fps, low VRAM" config, standalone for QA. Edit the 4 paths below, then run: powershell -NoProfile -ExecutionPolicy Bypass -File play_r161.p... |
| `launch_r100.ps1` | R100: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r101.ps1` | R101: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r102.ps1` | R102: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r103.ps1` | R103: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r151.ps1` | R151: R149 (THIN survives, 14.9) + WC_NO_BACK=1 (add-back #1 of our keys). |
| `launch_r152.ps1` | R152: R151 (THIN + WC_NO_BACK, 15.2) + SUBMIT_FRAMES=2 (add-back #2). |
| `launch_r153.ps1` | R153: R151 (THIN + WC_NO_BACK, 15.2) + RELAY_COPY=1 (add-back #3; SUBMIT_FRAMES=2 dropped as neutral in R152). |
| `launch_r154.ps1` | R154: R153 (THIN+WC_NO_BACK+RELAY_COPY, 15.5) + CARD_AWAKE=turns (compute-0 keep-awake 20s on / 20s off, split with awake_split.py). |
| `launch_r155.ps1` | R155: R153 (THIN+WC_NO_BACK+RELAY_COPY+CARD_AWAKE=1, 15.5) + QUEUE2=3 (add-back #4). |
| `launch_r156.ps1` | R156: R153 base (15.5) + lock-relief bundle TEXTURE_ASIDE=1 MIRROR_FAST=1 MADE_LOCKS=1 (profile prof155: HostHeap::textures_now + Made::lock = top contended locks on all our threads). |
| `launch_r158.ps1` | R158: R157 (R156 env, ports binary) + VRAM ports from VIctory-NVIDIA: VICTORY_ALLOCATOR_TRIM=1 (allocators taken anew after 30s, idle lists + idle scratch let go) + VICTORY_SPARE_SCALE=1 (empty texture blocks capped at budget/32). Judge S=/D= GB in run158.usag... |
| `launch_r159.ps1` | R159: base env (R156/R157) on the memcount binary: 'memory by site' log line itemizes card vs shared live bytes by where we made them (file:line of the buffer maker's caller, pool blocks, opened title memory). ALLOCATOR_TRIM/SPARE_SCALE off. Goal: name the ~8.... |
| `launch_r160.ps1` | R160: base env + VICTORY_WINDOWS_BAR_MB=6144: loose title-memory windows (R159: shadow.rs:5549 = 5.06 GB SHARED in 1153 windows, read by shaders over PCIe) go to card memory the CPU maps (GPU_UPLOAD heap, ReBAR/SAM) with no PC-side copy. Check log 'card memory... |
| `launch_r161.ps1` | R161: R160 base + VICTORY_POOL_SMALL=1 (textures &lt;=64 KiB placed at 4 KiB multiples) in blocks of their own (VICTORY_POOL_SMALL_APART default on, ported from VIctory-NVIDIA: mixed blocks read black). Goal: shrink texture blocks (R160 5.2 GB, 2.5 GB free) so th... |
| `launch_r162.ps1` | R162: R161 base + VICTORY_WINDOWS_BAR_PERCENT=90 (windows may go to VRAM until 90% of budget is used, was a fixed 80%; R161 left 1.74 GB of windows shared). Judge: shared GB, windows in VRAM, textures waiting-for-memory, fps, removal. |
| `launch_r164.ps1` | R161: R160 base + VICTORY_POOL_SMALL=1 (textures &lt;=64 KiB placed at 4 KiB multiples) in blocks of their own (VICTORY_POOL_SMALL_APART default on, ported from VIctory-NVIDIA: mixed blocks read black). Goal: shrink texture blocks (R160 5.2 GB, 2.5 GB free) so th... |
| `launch_r165.ps1` | R162: R161 base + VICTORY_WINDOWS_BAR_PERCENT=90 (windows may go to VRAM until 90% of budget is used, was a fixed 80%; R161 left 1.74 GB of windows shared). Judge: shared GB, windows in VRAM, textures waiting-for-memory, fps, removal. |
| `launch_r176.ps1` | R161: R160 base + VICTORY_POOL_SMALL=1 (textures &lt;=64 KiB placed at 4 KiB multiples) in blocks of their own (VICTORY_POOL_SMALL_APART default on, ported from VIctory-NVIDIA: mixed blocks read black). Goal: shrink texture blocks (R160 5.2 GB, 2.5 GB free) so th... |
| `launch_r177.ps1` | R161: R160 base + VICTORY_POOL_SMALL=1 (textures &lt;=64 KiB placed at 4 KiB multiples) in blocks of their own (VICTORY_POOL_SMALL_APART default on, ported from VIctory-NVIDIA: mixed blocks read black). Goal: shrink texture blocks (R160 5.2 GB, 2.5 GB free) so th... |
| `launch_r178.ps1` | R161: R160 base + VICTORY_POOL_SMALL=1 (textures &lt;=64 KiB placed at 4 KiB multiples) in blocks of their own (VICTORY_POOL_SMALL_APART default on, ported from VIctory-NVIDIA: mixed blocks read black). Goal: shrink texture blocks (R160 5.2 GB, 2.5 GB free) so th... |
| `launch_r179.ps1` | R161: R160 base + VICTORY_POOL_SMALL=1 (textures &lt;=64 KiB placed at 4 KiB multiples) in blocks of their own (VICTORY_POOL_SMALL_APART default on, ported from VIctory-NVIDIA: mixed blocks read black). Goal: shrink texture blocks (R160 5.2 GB, 2.5 GB free) so th... |
| `launch_r193.ps1` | R193: R192 stack + VICTORY_CARD_ROOM_FOR_TARGETS_MB=1024 (was default 3072: the texture room rule kept 3072 MB minus targets made, ~2.3 GB phantom, closing the texture queue in transit). Judge: transit fps + 'waiting for their memory' in transit, dedicated vs ... |
| `launch_r193b.ps1` | R193b (warm-cache retry of R193): R192 stack + VICTORY_CARD_ROOM_FOR_TARGETS_MB=1024 (was default 3072: the texture room rule kept 3072 MB minus targets made, ~2.3 GB phantom, closing the texture queue in transit). Judge: transit fps + 'waiting for their memor... |
| `launch_r195.ps1` | R195: R194 minus VICTORY_CARD_ROOM_FOR_TARGETS_MB (= R192 stack minus LIBRARY_LOCK). Attribution: did the 23.7 fps / 16.6 transit of R194 come from the pipeline lock alone? |
| `launch_r196.ps1` | R196: R194 minus VICTORY_TITLE_PRIORITIES=0 (title thread priorities back to default: streaming pager boost). BR audit 11/29 suspect #2 after LIBRARY_LOCK. |
| `launch_r197.ps1` | R197 = R194b: exact repeat of R194 (base candidate) for the median. Interleave with R195b next. |
| `launch_r198.ps1` | R198: R194 + VICTORY_CARD_AWAKE=0 (no keep-clocks compute loop; Compute 0 was pinned at 100% by it). One delta. |
| `launch_r199.ps1` | R199: R194 + VICTORY_WINDOW_KB=1024 + VICTORY_WINDOW_TAILS=1 (windows cut to what is read, not whole 4 MiB cells: less BAR VRAM, less shared spill, less refresh). |
| `launch_r200.ps1` | R200: R194 + WINDOWS_BAR_MB 4096->3072 (1 GB of card memory back to textures: do the ~150 textures waiting for memory in prison, the pop-ins, go away? cost: windows spill to shared). |
| `launch_r201.ps1` | R201: R194 + VICTORY_DSTORAGE_LOG=logs\run201.stream.tsv (streaming log: per-request queue/start/done, status seen, xmem map costs per second). Diagnostic, judge fps cost too. |
| `launch_r202.ps1` | R202: R201 (R194 + streaming log) + VICTORY_ALIAS_SAME=1: tile page remaps to the page already shown are skipped. New binary (alias counters). Judge: alias ms/s in bursts, seen_ms, time to prison, prison fps. |
| `launch_r203.ps1` | R203: R201 (R194 + streaming log) + VICTORY_MAP_THREADS=auto (groups of 64 pages under one lock hold, syscalls on 16 threads while mapping is busy; 1 otherwise). Judge: mapping ms/waits in bursts, seen_ms, prison fps. |
| `launch_r204.ps1` | R204: R201 env (R194 + streaming log) on the al_runon counter binary: how many tile-remap pages continue the previous page source (one view could show both). Also a base repeat under RDP. |
| `launch_r205.ps1` | R205: R201 env (R194 + streaming log) on the DIAGNOSTICS binary (target-diag) + VICTORY_TIMELINE at 40/70/100 s, 8 frames: who holds the address-space lock in loading bursts (kernel calls >20us by thread). |
| `launch_r206.ps1` | R206: R201 env (R194 + streaming log), release binary, with elevated WPR CPU+GPU traces (trace_run.ps1): loading 60-120 s, steady 200-225 s. Cap 330 s for the second trace. |
| `launch_r255.ps1` | R255: R254 env (R252 env, filter v3 verify) WITHOUT xperf + VICTORY_DSTORAGE_LOG=logs\ds255.tsv (per-request R/S/P lines). Goal: does DirectStorage completion latency (in-order status entries; title polls entry 0 in a SleepEx loop = tid 37368 in tprof254, pres... |
| `launch_r256.ps1` | R256: R255 env exact + BC7 BCPACK FIX (guest bcpack.rs: pixel-0 index word read, 73% of BC7 blocks were wrong; SWAR decoder 2.5x BC7). Binary 12/01 03:07. Judge: texture flicker (user), BC7 MB/s in ds256.tsv (R255 ~10 MB/s), transit fps. Was R255: R254 env (R2... |
| `launch_r257.ps1` | R257: R256 env exact + prof257 xperf in PRISON (prof_when_prison.ps1, 20 s after 45 s settle): fresh submit-lane profile on the current binary to design the lane split (prof241 was an older env). Was R256: R255 env exact + BC7 BCPACK FIX (guest bcpack.rs: pixe... |
| `launch_r258.ps1` | R258: R257 rerun (capture did not fire in R257): R256 env exact + prof258 xperf in prison. Was R258(=R257): R256 env exact + prof258 xperf in PRISON (prof_when_prison.ps1, 20 s after 45 s settle): fresh submit-lane profile on the current binary to design the l... |
| `launch_r259.ps1` | R259: R258 rerun with setup-log unlocked: R256 env exact + prof259 xperf in prison. Was: R257 rerun (capture did not fire in R257): R256 env exact + prof259 xperf in prison. Was R259(=R257): R256 env exact + prof259 xperf in PRISON (prof_when_prison.ps1, 20 s ... |
| `launch_r260.ps1` | R260: LANE ASKER A/B. R260 env (R256 env) + VICTORY_ASK_REUSE=1 + VICTORY_ASK_HELPER=1 with VICTORY_AB=15,VICTORY_ASK_HELPER (on phases: thread 'victory-asker' asks last frame's ranges after submissions arrive; lane skips pieces covered since their mark; cover... |
| `launch_r261.ps1` | R261: LANE ASKER v2 A/B (per-run holds, 8 ms default; v1 R260 +1.2 ms from hold_all contention). R261 env (R256 env) + VICTORY_ASK_REUSE=1 + VICTORY_ASK_HELPER=1 with VICTORY_AB=15,VICTORY_ASK_HELPER (on phases: thread 'victory-asker' asks last frame's ranges ... |
| `launch_r262.ps1` | R262: A/B VALIDATION (user 12/01: prove the A/B works). R256 env (ASK_REUSE/HELPER off) + VICTORY_AB=15,VICTORY_AB_PROBE: on phases the submit lane sleeps 50 ms per present (ab.rs probe). PASS = probe-on phases ~+50 ms/frame vs off in ab_phases.py. Binary 12/0... |
| `launch_r263.ps1` | R263: WIDE INLINE A/B. R256 env + VICTORY_AB=15,VICTORY_WIDE_INLINE: on phases every wide() job runs on the caller (no wakes, no tail). Kill: inline-minus-spread >= +0.4 ms median. Binary 12/01 04:44. |
| `launch_r264.ps1` | R264: FAULT FILTER v4 (run-split: a refused VirtualProtect run is halved until only the in-place blocks are refused; refused MB on the line). R256 env (FILTER=1 verify) + VICTORY_AB=15,VICTORY_FAULT_FILTER (on phases skip clean blocks, as R253). Binary 12/01 ~... |
| `launch_r265.ps1` | R265: R264 rerun on the CENSUS binary (filter protector: per-pass why-not-filtered split on the askings line). Was R264: FAULT FILTER v4 (run-split: a refused VirtualProtect run is halved until only the in-place blocks are refused; refused MB on the line). R25... |
| `launch_r266.ps1` | R266: WIDE FEW A/B. R256 env + VICTORY_AB=15,VICTORY_WIDE_FEW: on phases wide() wakes at most 3 of 6 workers, one per job (prof259: ~3.5 ms/frame of lane kernel time = thread wakes; R263 inline +5.5 = parallelism needed; guest WIDE_HALF/R242: extra helpers ste... |
| `launch_r267.ps1` | R267: WRITE-SITE CENSUS. R256 env (FAULT_FILTER=1 verify) + VICTORY_FILTER_SITES=1 (cold=1: every block clean one frame is protected; each write fault's instruction counted; top 40 sites logged every 10 s). Decides: site rewriting (few hundred sites cover 99%)... |
| `launch_r268.ps1` | R268: REFUSED-OVERLAP CENSUS. R256 env (FAULT_FILTER=1 verify), binary with filter refusals logging the title buffers over each refused run (shadow::overlaps) for 60 lines + refused MB by VirtualProtect. Question: is in-place memory asked because aliased buffe... |
| `launch_r269.ps1` | R269: WRITE-SITE CENSUS WITH IN-PLACE OFF. R267 env + VICTORY_INPLACE=0, so memory the card read in place becomes protectable and its writers fault. Decides whether site rewriting can cover ALL writers of GPU-read memory (few sites = feasible). |
| `launch_r270.ps1` | R270: MIMALLOC A/B. R256 env + VICTORY_AB=15,VICTORY_MIMALLOC: on phases our new small blocks come from mimalloc (own 64 GB reservation above 1 TiB) instead of the system heap (prof259: ~1.6 ms/frame heap on the lane). Kill: &lt; 0.8 ms/frame lane gain over >=20 ... |
| `launch_r271.ps1` | R271: MIMALLOC (rerun of R270, arena split to 2x8 GB: v3 caps arenas at 16 GB) A/B. R256 env + VICTORY_AB=15,VICTORY_MIMALLOC: on phases our new small blocks come from mimalloc (own 64 GB reservation above 1 TiB) instead of the system heap (prof259: ~1.6 ms/fr... |
| `launch_r272.ps1` | R272: PLAIN CONFIRM of two A/B winners on R256 env: VICTORY_MIMALLOC=1 (R271 -1.30 ms/45 pairs) + VICTORY_FAULT_FILTER=2 skip (R265 -0.60 ms/40 pairs). Judge prison median vs R256/R257/R259 (23.1/24.2/24.5), no removal, memory stable. |
| `launch_r273.ps1` | R273: SUBMIT MERGE A/B on the R272 base (MIMALLOC=1 + FAULT_FILTER=2) + VICTORY_AB=15,VICTORY_TITLE_SUBMIT_MERGE (ReVIctory submit_merge.rs port, stub gated by the A/B word). Kill: &lt; 0.8 ms/frame over >=20 pairs -> drop. ReVIctory measured 27.8 -> 29.0 fps, su... |
| `launch_r274.ps1` | R274: BASE = R272 (MIMALLOC=1 + FAULT_FILTER=2) + VICTORY_TITLE_SUBMIT_MERGE=1 (R273 A/B -0.20 med / -0.24 mean ms over 45 pairs, ~2.3 standard errors: small but real, banked on user review). |
| `launch_r275.ps1` | R275: CODE-vs-BOX TEST. R256 env EXACT, last night's code (R266 state rebuilt from backups in victory-r266-tree: no sites/overlaps/mimalloc/submit-merge), today's box. ~20 = box slowdown; ~23 = new code regressed. |
| `launch_r276.ps1` | R276: R274 + VICTORY_MADE_TALLY=1 (creation census: committed upload/uav/shared buffers + MakeResident per site, transit vs prison). Was R274: BASE = R272 (MIMALLOC=1 + FAULT_FILTER=2) + VICTORY_TITLE_SUBMIT_MERGE=1 (R273 A/B -0.20 med / -0.24 mean ms over 45 ... |
| `launch_r277.ps1` | R277: R276 + VICTORY_UPLOAD_POOL=1 (list uploads from a spare pool; R276 census: 55/s fresh shared buffers = ~114 ms/s in prison). R276 was: R274 + VICTORY_MADE_TALLY=1 (creation census: committed upload/uav/shared buffers + MakeResident per site, transit vs p... |
| `launch_r278.ps1` | R278: R277 + FRAME_INTERVAL_MS=0 (no frame wait, loader rate 1000 = no title limiter) + TIMER_LOG=1 (frame-time bands); safety check for the 9800X3D 60fps prompt. R277 was: R276 + VICTORY_UPLOAD_POOL=1 (list uploads from a spare pool; R276 census: 55/s fresh s... |
| `launch_r279.ps1` | R279: CODE-vs-BOX #2. The exact R194 binary (to-team snapshot bin, 23.7 prison on 11/30) with the exact R194 env, today, High Performance plan. ~23 = today's code/env lost it; ~19-20 = box. |
| `launch_r281.ps1` | R281: PROFILE twin of R259. R259 env exact (R256 env), last-night code (victory-r266-tree, as R275), today (Ultimate, apps closed) + prof281 xperf in prison via prof_when_prison.ps1. Compare to prof259 (24.5 fps): where do the extra ~10 ms/frame go? |
| `launch_r282.ps1` | R282: R274 base exact, after box fixes: cold boot, microcode 0 (mcupdate renamed), hypervisor OFF (VBS 0, Windows Hello ESS off), Ultimate plan. Judge vs R274 20.0 / R259 24.5. |
| `launch_r283.ps1` | R283: R282 exact (R274 base) + uncore fixed 3.0 GHz via ThrottleStop (MSR 0x620 was 12/16 -> 30/30). Copies back to 11.3 GB/s. Judge vs R282 21.6 / R259 24.5. |
| `launch_r284.ps1` | R284: R283 exact (R274 base) but uncore 12/30 (ThrottleStop Cache Ratio, CPU decides) instead of fixed 30/30. Judge vs R283 27.9. |
| `launch_r285.ps1` | R285: LEAN MEMORY. R284 (R274 base, uncore 12/30, Balanced) minus TEXTURE_CATCHUP/TEXTURE_STAGE_MS (M1) + LEVELS_ON_DEMAND=1 (M2) + RESIDENCY=1 (M3). Mimalloc kept (M4 would cost lane time). Judge fps vs R284 27.2 + RAM/VRAM (usageloop fixed) + user watches fl... |
| `launch_r286.ps1` | R286: CLEAN BASE = R283 behaviour, flags cleaned (12/02 audit, FLAGS-AUDIT-20261202.md). Dropped: dead (PORT_CONSTANTS_ORDER, _ALONE), same-as-default (WIDE_BACK=1, WIDE_WAKE=0, SKIP_FAULTING=1, PORT_CBV=0, TEXTURE_ROOM_PERCENT=90), diagnostics (WRITE_CENSUS, ... |
| `launch_r287.ps1` | R287: R286 clean base + in-run A/B VICTORY_AB=15,VICTORY_MIMALLOC (15 s phases; read with ab_phases.py 287) |
| `launch_r288.ps1` | R288: R286 clean base + in-run A/B VICTORY_AB=15,VICTORY_TITLE_SUBMIT_MERGE (15 s phases; read with ab_phases.py 288) |
| `launch_r289.ps1` | R289: R286 clean base + in-run A/B VICTORY_AB=15,VICTORY_FAULT_FILTER (15 s phases; read with ab_phases.py 289) |
| `launch_r290.ps1` | R290: R286 clean base + in-run A/B VICTORY_AB=15,VICTORY_ASK_SPREAD (15 s phases; read with ab_phases.py 290) |
| `launch_r291.ps1` | R291: R286 clean base + in-run A/B VICTORY_AB=15,VICTORY_MAP_THREADS (15 s phases; read with ab_phases.py 291) |
| `launch_r292.ps1` | R292: R286 clean base + in-run A/B VICTORY_AB=15,VICTORY_JOIN_PARTS (15 s phases; read with ab_phases.py 292) |
| `launch_r293.ps1` | R293: R286 clean base + in-run A/B VICTORY_AB=15,VICTORY_UPLOAD_AHEAD (15 s phases; read with ab_phases.py 293) |
| `launch_r294.ps1` | R294: DStorage->VRAM census = R286 + VICTORY_STREAM_CENSUS=1 (watch.rs stream_line: DStorage MB landed, title copy steps / refreshes / texture detiles that read streamed blocks). Plain run, judge census in TRANSIT. Kill: if streamed-sourced CPU work &lt; 2 ms/fra... |
| `launch_r296.ps1` | R296: Series X console mode on R286 base (13.5 GB title memory, device type 0x64; last tried R4). Judge boot, render res, prison+transit fps, VRAM |
| `launch_r298.ps1` | R298: COPY CENSUS (R286 + VICTORY_STREAM_CENSUS=1 on the build with fill-kind counters): which fills make the frame line's ~20 MB copies (scratch / constants / buffer starts / placed). Plain run. |
| `launch_r300.ps1` | R300: DROP CENSUS (R298 env minus STREAM_CENSUS + VICTORY_DROP_CENSUS=1) + screen grabs every 15 s: name the ~290 dropped draws/frame (missing decals, phone screen, red/blue lights the owner saw in transit). |
| `launch_r301.ps1` | R301: R300 + 0x0c raw-program fix (native.rs) + census queue state on being-made drops. Same env. |
| `launch_r302.ps1` | R302: R301 + census names (container CS_ strings) + builder-off tag first. Same env. |
| `launch_r303.ps1` | R303: R299 (Series X 1080p + PC FSR + FG x2) + screen grabs every 10 s: find the red/blue lights the owner saw with frame gen. |
| `launch_r304.ps1` | R304: R302 env (Series S 720p base + DROP_CENSUS) on the build with the MESH (X,0,0)->(X,1,1) fix (indirect.rs single + batch clamp; terrain records D3D12 dropped). Screens every 10 s. |
| `launch_r305.ps1` | R305: R304 + VICTORY_PICKED_WRITES=1 (guest default on: torn/flashing skinned triangles, refresh over shader writes through picked views). Screens every 10 s. |
| `launch_r306.ps1` | R306: R296 (Series X 1080p, no FSR, no FG) + DROP_CENSUS + screens every 10 s: are the red/blue blobs of R303 Series X lighting or frame gen? |
| `launch_r307.ps1` | R307: R303 (Series X 1080p + PC FSR) WITHOUT frame gen + screens 10 s: are the R303 blobs FSR or FG? |
| `launch_r308.ps1` | R308: R304 env on the build with the PAINTED_EVERY/HEAP_RECHECK_EVERY port (guest: painted textures looked at every 8 frames, all others every 300 after the schedule) + XMemFreeDefault 32-bit freed fix. Screens every 10 s. |
| `launch_r309.ps1` | R309: R308 env + RECHECK_KEEP_UNMAPPED (late looks finding memory streamed out keep the slot texture; R308 had 16k slots waiting for memory vs 180). Screens every 10 s. |
| `launch_r310.ps1` | R310: CAPTURE run = R309 env on the DIAGNOSTICS binary (target-diag, built 12/02): frames 1500/2500/3500/5000 after the first world frame saved + every draw listed (pipeline, state, targets, slots), to find the vest-text decal pass. |
| `launch_r311.ps1` | R311: BAKE LIST run = R309 env on the DIAGNOSTICS binary: every decoration bake draw listed after its upload pass (shaders, state, targets, slots its constants name), to find the bake that leaves the prison vest without its text. |
| `launch_r312.ps1` | R312: R309 env + BAKE_SOURCES fix (slots a decoration bake names made due before it; R311 found 3 decoration bakes reading slots not yet uploaded). Screens every 10 s. |
| `launch_r313.ps1` | R313: R312 env + TEXTURE_NO_WAIT=0 (guest play set; guest05 shows vest text + wall decals on RX 6800). Screens every 10 s. |
| `launch_r314.ps1` | R314: R312 env MINUS ours-only/guest-off switches (bisect group A: NEUTRAL_EYES TEXTURE_ASIDE POOL_SECTIONS POOL_SMALL MIRROR_FAST FAULT_FILTER MADE_LOCKS WC_BAR INPLACE PORT_CONSTANTS PORT_JOURNAL TEXTURE_CATCHUP TEXTURE_STAGE_MS BURY_LAG CARD_ROOM_FOR_TARGET... |
| `launch_r314b.ps1` | R314b: RELAY=0 + R312 env MINUS ours-only/guest-off switches (bisect group A: NEUTRAL_EYES TEXTURE_ASIDE POOL_SECTIONS POOL_SMALL MIRROR_FAST FAULT_FILTER MADE_LOCKS WC_BAR INPLACE PORT_CONSTANTS PORT_JOURNAL TEXTURE_CATCHUP TEXTURE_STAGE_MS BURY_LAG CARD_ROOM... |
| `launch_r315.ps1` | R315: R312 env MINUS VICTORY_OUTPUT=1280x720 (title default output, 1080p as guest05 which shows the INMATE vest text). Decal check. |
| `launch_r316.ps1` | R316: R312 env + VICTORY_PRELUDE_UPLOAD=1 + new UPLOAD_GUARD port (guest LEONIDA_UPLOAD_GUARD, default on): decoration bake copy not overwritten by a prelude upload from another list. Decal check. |
| `launch_r317.ps1` | R317: R316 (guard+prelude) + guest group B (switches guest sets that our code has): TEXTURE_NO_WAIT=0 RELAY=0 FETCH_CHECK=1 STORE_BESIDE=1 RT_RESOLVE=1 DYNAMIC_SLOTS=524288 PIPELINE_WAIT_MS=10000 CARD_BUFFERS_MB=1536 INDIRECT_BATCH=4 CARD_AWAKE=0 ACTIVATE_RAYS... |
| `launch_r318.ps1` | R318: R316 (guard+prelude) + VICTORY_BVH_INPUT_SKIP=0 (the 4 skinning computes 3cf39f44/904e7a51/82a2ad6d/e06a21f1 run again; suspect ped skin/tattoo bake). Decal + spikes check. |
| `launch_r319.ps1` | R319: R316 (guard+prelude) with a FRESH EMPTY cache dir (victory-cache-fresh319: shaders + pipeline library rebuilt). Stale-cache test (user idea). Boot/transit kill rules widened. |
| `launch_r320.ps1` | R320: friend package fixes-20261201 bin/victory.exe (12/01 13:38) + its R274 env, our save. Decal check: does the OLD binary show INMATE here? |
| `launch_r321.ps1` | R321: STRIPPED env on current binary: only dirs + RELAY=0 + NEUTRAL_EYES + AMBIENT + SKIP_FAULTING + output/interval/keys. Everything else at code defaults. Decal/spike check: is one of OUR speed levers the cause? |
| `launch_r322.ps1` | R322: R274 env + new binary with VICTORY_COPY_CLIP (default on; guest/edsuuu port: texture copies larger than the destination level cut to it). Decal check: INMATE vest text, left wall, spikes. |
| `launch_r323.ps1` | R323: R274 env + VICTORY_RDNA_FLOAT=0 (no RDNA float shortcuts: legacy mul/max-min/med3/fract spelled out as on other hosts; tuned on 7900XTX). Retranslates shaders (cache key). Decal/spike check. |
| `launch_r324.ps1` | R324: TRACE (ours) = R274 env on DIAG binary (target-diag 13:12, + dump-file trigger) + VICTORY_CAPTURE + LIST_SLOTS ped PS + DUMP_TARGETS. Same capture as guest07 frame 3058; dump asked by hand at user's view. |
| `launch_r325.ps1` | R325: R274 env + current release binary, DATA DIR = copy of guest's data folder (its saves/Player profile/settings/telemetrycache). Persisted game state test for vest INMATE/spikes. |
| `launch_r325b.ps1` | R325: R274 env + current release binary, DATA DIR = copy of guest's data folder (its saves/Player profile/settings/telemetrycache). Persisted game state test for vest INMATE/spikes. |
| `launch_r326.ps1` | R326: TRACE ours at 1080p OUTPUT (render 1280x720 like guest) = R324 minus VICTORY_OUTPUT. Diag binary + dump trigger + LIST_SLOTS ped + DUMP_TARGETS. Question: does the player texture get mip0 (view 0+8, fully mapped) at guest's render size? |
| `launch_r327.ps1` | R327: rdna3-tester 02-12 tree (rdna3-tester-src, built from source, DIAG + our dump trigger) with HIS Play-VIctory-SeriesX.cmd env (Series X default console) + same ped capture as R324/guest07. Fresh cache dir. No auto-kill: user looks at the vest, dump asked ... |
| `launch_r327b.ps1` | R327b (= R327 with RELAY=0 + RELAY_COPY=0: R327 device-removed in boot with his RELAY=2): rdna3-tester 02-12 tree (rdna3-tester-src, built from source, DIAG + our dump trigger) with HIS Play-VIctory-SeriesX.cmd env (Series X default console) + same ped capture... |
| `launch_r327c.ps1` | R327c: rdna3-tester 02-12 tree (target-diag, + our dump trigger) with his NEWEST profile Play-TEST-V51-RTOFF.cmd flags EXACT, except RELAY=0/RELAY_COPY=0 (R327 RELAY=2 = device removed in boot on RX 6800). + frame-info log + ped capture. No auto-kill. |
| `launch_r328.ps1` | R328: Acontese-Nvidia-main (12/02 zip, @WORK@\acontese-src, built from source, RELEASE) with its own `victory play` built-in SETTINGS (play.rs, 48 switches) via `run`, except RELAY=0/RELAY_COPY=0 (relay kills boot on RX 6800). Series S, stock output (no VICTOR... |
| `launch_r328b.ps1` | R328b (retry of R328, title crash in transit at 3 min): R328 = Acontese-Nvidia-main (12/02 zip, @WORK@\acontese-src, built from source, RELEASE) with its own `victory play` built-in SETTINGS (play.rs, 48 switches) via `run`, except RELAY=0/RELAY_COPY=0 (relay ... |
| `launch_r329.ps1` | R329: rdna3-tester R274-v51 tree (zip SHA DA5F0C2F, @WORK@\rdna3-tester-v51-src, built from source RELEASE) with HIS Play-rdna3-tester-v51-RTOFF.cmd flags EXACT (Series X, 1080p, interval 16.667, RELAY=1). Our cache + data dir. User visual + perf. No auto-kill... |
| `launch_r330.ps1` | R330: BAKE-ATLAS DUMP (ours) = R324 env on DIAG binary, capture + DUMP_TARGETS + DUMP_SIZE=2048x2048; atlas_drive.ps1 asks dump 600 at the first decoration bake, refills to 1800 ops, then stops. Compare with guest10. |
| `launch_r331.ps1` | R331: BC1 BAKE-RESULT DUMP (ours diag rebuilt 17:49 with copy-destination dump + BC1 decode + raw .bc) = R330 with DUMP_SIZE=128x128; dump 600 from the first bake, refills to 1800 ops. Compare with guest12. |
| `launch_r332.ps1` | R331: BC1 BAKE-RESULT DUMP (ours diag rebuilt 17:49 with copy-destination dump + BC1 decode + raw .bc) = R330 with DUMP_SIZE=256/512/1024; dump 600 from the first bake, refills to 1800 ops. Compare with guest13. |
| `launch_r333.ps1` | R333: PER-DRAW VEST TRACE (ours diag 12/02 night, VICTORY_DRAW_DUMP=853x480 = our albedo at 720p output) = R324 env; USER drives to the vest, then trigger_dump.ps1 run333_capture 5. Compare with guest14. |
| `launch_r334.ps1` | R334: SLOT DUMP (ours diag rebuilt: VICTORY_DUMP_SLOTS=1 + LIST_SLOTS 94d28115) = R324 env; USER drives to the vest, then trigger_dump.ps1 run334_capture 2. Compare with guest15. |
| `launch_r335.ps1` | r335: SLOT DUMP (ours diag rebuilt: VICTORY_DUMP_SLOTS=1 + LIST_SLOTS 94d28115) = R324 env; USER drives to the vest, then trigger_dump.ps1 run335_capture 2. Compare with guest15. |
| `launch_r336.ps1` | R336: R283 env (today base) with the SUBMISSION path put back to R104 style: THIN=0 RELAY=0, no RELAY_COPY / PORT_DESCRIPTORS / PORT_CONSTANTS_ORDER(_ALONE) / TITLE_SUBMIT_MERGE. Visual check: phone screen, geometry spikes, texture pops (cur104 = clean, R283 e... |
| `launch_r337.ps1` | R337: R283 env + THIN=0 ONLY from the submission group (relay/ports/merge stay on: are spikes/flashes THIN?) + memory-placement/write-tracking group reverted to R104 (no WC_NO_BACK, WC_BAR, WINDOWS_BAR_MB/PERCENT, FAULT_FILTER: does the phone screen come back?... |
| `launch_r338.ps1` | R338: R337 + TEXTURE side back to R104 (no TEXTURE_CATCHUP=0, STAGE_MS=16, POOL_SMALL, CARD_ROOM_FOR_TARGETS_MB): phone screen? Was: R283 env + THIN=0 ONLY from the submission group (relay/ports/merge stay on: are spikes/flashes THIN?) + memory-placement/write... |
| `launch_r339.ps1` | R339: R338 + no OUTPUT=1280x720 / UPSCALER=6 (default title resolution, as R104): phone screen? Was: R337 + TEXTURE side back to R104 (no TEXTURE_CATCHUP=0, STAGE_MS=16, POOL_SMALL, CARD_ROOM_FOR_TARGETS_MB): phone screen? Was: R283 env + THIN=0 ONLY from the ... |
| `launch_r340.ps1` | R340: R339 + MEMORY PLACEMENT back to R104: INPLACE_BIG=1 INPLACE_UAV=1 ENSURE_ONCE=1 HOST_PRESSURE=1 SPARE_MB=1024 UPLOAD_POOL=1 TEXTURE_ROOM_PERCENT=95, no MIMALLOC. Phone screen? User drives. |
| `launch_r341.ps1` | R341: R340 + TIMING back to R104 (SLEEP_ZERO=3 SLEEP_WAKE=1 SUBMIT_FRAMES=2 WIDE_SPIN=100 LIBRARY_LOCK=1 ASK_SPREAD=1 SLOT67_HR=E_INVALIDARG DRED=light) + counters/logs off (no DSTORAGE_LOG WRITE_CENSUS ASK_REPEATS WIDE_WAKE). Left vs cur104: relay/ports/merge... |
| `launch_r342.ps1` | R342: R341 (phone OK) minus thread timing (no SLEEP_ZERO SLEEP_WAKE SUBMIT_FRAMES WIDE_SPIN). Phone stays -> cause in LIBRARY_LOCK/ASK_SPREAD/SLOT67/DRED/logs; goes -> timing. User drives. |
| `launch_r343.ps1` | R343: R341 (phone OK) minus SUBMIT_FRAMES and WIDE_SPIN (keeps SLEEP_ZERO=3 SLEEP_WAKE=1). Phone stays -> sleeps; goes -> SUBMIT_FRAMES/WIDE_SPIN. User drives. |
| `launch_r346.ps1` | R346: PHONE TRACE on the DIAG binary, R343 env (PHONE THERE): capture + target dumps; user says now at the phone, trigger_dump.ps1 run346_capture 2. |
| `launch_r347.ps1` | R347: PHONE TRACE on the DIAG binary, R345 env (PHONE GONE): capture + target dumps; user says now at the phone, trigger_dump.ps1 run347_capture 2. |
| `launch_r348.ps1` | R348: PHONE TRACE retry (R346 dump landed after the shot; USER triggers dump 8 at first sight of the phone) on the DIAG binary, R343 env (PHONE THERE): capture + target dumps; user says now at the phone, trigger_dump.ps1 run348_capture 2. |
| `launch_r349.ps1` | R349: PHONE TRACE retry (R346 dump landed after the shot; USER triggers dump 8 at first sight of the phone) on the DIAG binary, R343 env (PHONE THERE): capture + target dumps; user says now at the phone, trigger_dump.ps1 run349_capture 2. |
| `launch_r350.ps1` | R350: PHONE TRACE retry (R346 dump landed after the shot; USER triggers dump 8 at first sight of the phone) on the DIAG binary, R343 env (PHONE THERE): capture + target dumps; user says now at the phone, trigger_dump.ps1 run350_capture 2. |
| `launch_r351.ps1` | R351: PHONE TRACE on the DIAG binary, R345 env (PHONE GONE): capture + target dumps; user says now at the phone, trigger_dump.ps1 run351_capture 2. |
| `launch_r352.ps1` | R352: PHONE TRACE on the DIAG binary, R345 env (PHONE GONE): capture + target dumps; user says now at the phone, trigger_dump.ps1 run352_capture 2. |
| `launch_r353.ps1` | R353: PHONE TRACE on the DIAG binary, R345 env (PHONE GONE): capture + target dumps; user says now at the phone, trigger_dump.ps1 run353_capture 2. |
| `launch_r354.ps1` | R354: PHONE TRACE retry (R346 dump landed after the shot; USER triggers dump 8 at first sight of the phone) on the DIAG binary, R343 env (PHONE THERE): capture + target dumps; user says now at the phone, trigger_dump.ps1 run354_capture 2. |
| `launch_r355.ps1` | R355: PHONE TRACE on the DIAG binary, R345 env (PHONE GONE): capture + target dumps; user says now at the phone, trigger_dump.ps1 run355_capture 2. |
| `launch_r356.ps1` | R356: PHONE TRACE retry (R346 dump landed after the shot; USER triggers dump 8 at first sight of the phone) on the DIAG binary, R343 env (PHONE THERE): capture + target dumps; user says now at the phone, trigger_dump.ps1 run356_capture 2. |
| `launch_r357.ps1` | R357: R345 env (phone GONE) on the release binary with VICTORY_WC_BACK_SMALL (default 4096: small shader writes in WC copies copied back; exposure 32 B -> light culling). Expect phone screen back. |
| `launch_r358.ps1` | R358: R345 env (phone GONE) diag ops-only capture + WC_BACK_SMALL=65536 (covers the 0x1800 light table) + Enter at frame 1000 (frame keys) + no pow2 snapshots. Phone back? |
| `launch_r359.ps1` | R359: GOOD env (R343, phone OK), diag ops-only capture + VICTORY_LIGHT_LOG=1 (title light-list globals per frame) + Enter at frame 100. Dump 3 at the phone. |
| `launch_r359b.ps1` | R359b: GOOD env (R343, phone OK), diag ops-only capture + VICTORY_LIGHT_LOG=1 (title light-list globals per frame) + Enter at frame 100. Dump 3 at the phone. |
| `launch_r360.ps1` | R360: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r361.ps1` | R361: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r362.ps1` | R362: GOOD env (R343, phone OK), diag ops-only capture + VICTORY_LIGHT_LOG=1 (title light-list globals per frame) + Enter at frame 100. Dump 3 at the phone. |
| `launch_r363.ps1` | R363: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r364.ps1` | R364: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r365.ps1` | R365: GOOD env (R343, phone OK), diag ops-only capture + VICTORY_LIGHT_LOG=1 (title light-list globals per frame) + Enter at frame 100. Dump 3 at the phone. |
| `launch_r366.ps1` | R366: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r367.ps1` | R367: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r368.ps1` | R368: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r369.ps1` | R369: GOOD env (R343, phone OK), diag ops-only capture + VICTORY_LIGHT_LOG=1 (title light-list globals per frame) + Enter at frame 100. Dump 3 at the phone. |
| `launch_r370.ps1` | R370: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r371.ps1` | R371: GOOD env (R343, phone OK), diag ops-only capture + VICTORY_LIGHT_LOG=1 (title light-list globals per frame) + Enter at frame 100. Dump 3 at the phone. |
| `launch_r372.ps1` | R372: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r373.ps1` | R373: GOOD env (R343, phone OK), diag ops-only capture + VICTORY_LIGHT_LOG=1 (title light-list globals per frame) + Enter at frame 100. Dump 3 at the phone. |
| `launch_r374.ps1` | R374: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r375.ps1` | R375: GOOD env (R343, phone OK), diag ops-only capture + VICTORY_LIGHT_LOG=1 (title light-list globals per frame) + Enter at frame 100. Dump 3 at the phone. |
| `launch_r376.ps1` | R376: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r377.ps1` | R377: GOOD env (R343, phone OK), diag ops-only capture + VICTORY_LIGHT_LOG=1 (title light-list globals per frame) + Enter at frame 100. Dump 3 at the phone. |
| `launch_r378.ps1` | R376: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r379.ps1` | R376: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r380.ps1` | R376: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r381.ps1` | R377: GOOD env (R343, phone OK), diag ops-only capture + VICTORY_LIGHT_LOG=1 (title light-list globals per frame) + Enter at frame 100. Dump 3 at the phone. |
| `launch_r382.ps1` | R376: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r383.ps1` | R376: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r384.ps1` | R376: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r385.ps1` | R376: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r386.ps1` | R376: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r388.ps1` | R376: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r389.ps1` | R376: BAD env (R345, phone black), diag ops-only capture + VICTORY_LIGHT_LOG=1 + Enter at frame 100. Dump 3 at the phone. |
| `launch_r71.ps1` | R71: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r72.ps1` | R72: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 3/3). |
| `launch_r73.ps1` | R73: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r74.ps1` | R74: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r75.ps1` | R75: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r77.ps1` | R77: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r78.ps1` | R78: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r79.ps1` | R79: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r81.ps1` | R81: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r82.ps1` | R82: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r83.ps1` | R83: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r84.ps1` | R84: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r85.ps1` | R85: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r86.ps1` | R86: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r87.ps1` | R87: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r88.ps1` | R88: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r89.ps1` | R89: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r90.ps1` | R90: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r91.ps1` | R91: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r92.ps1` | R92: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r93.ps1` | R93: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r94.ps1` | R94: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r95.ps1` | R95: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r96.ps1` | R96: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r97.ps1` | R97: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r98.ps1` | R98: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `launch_r99.ps1` | R99: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3). |
| `leaf_by_root.py` | CPU ms per game frame by root (title threads / ours) and leaf function, from a `profile` action samples text. |
| `leaf_callers.py` | Callers of one function of ours, only for samples whose top frame is that function, ms a frame. (12/24) |
| `ledger8.py` | 12/27: every V7 commit since the common base against Vodka Continued and V8. ledger8.py > V8-LEDGER.tsv |
| `less_waiting.py` | from the end: what is alive behind this place; next goes what ends the most lives upwards (its result) and begins the fewest (what it needs) |
| `lightdiff.py` | All lights the light job switched on in a snapshot (its output list, 0x148982290 + 32*i, |
| `line_top.py` | Hottest source lines of our exe, outermost function first, ms per frame. (12/23) |
| `line_what.py` | What lies in line in queue 0 while the first group is full and nobody of the second is in a job (12/26). usage: line_what.py &lt;jobs.bin> |
| `line_why.py` | Why the chain's jobs still stand in line (12/26): for each, from put to begin: until any worker began or ended anything it could have taken (nobody came), workers |
| `list_cost.py` | CPU of the list workers by function, ms a frame, whole recording (12/26). self = innermost frame of ours (driver and Windows below it counted apart). |
| `list_late.py` | Who ends the sending thread's waits for translated lists, and what that thread did meanwhile (12/26). |
| `list_life.py` | 12/27: the life of each list (LARP_PC_RENDER_LISTS=1) and what the card would do if lists went to it sooner. A simple play: a list runs when the one before is through and it is there; its |
| `list_play.py` | 12/27: what the frames would be if lists went to the card sooner, with the title's own wait in it: the recording of a frame begins when the title is ready AND the card is through with the second |
| `live_isa.py` | 12/26: which vector registers are alive at each instruction of a compiled program (RDNA 2 disassembly), where the peak is, and what is only carried over it. |
| `live_round.ps1` | Steps a PLAY-LARP-CPUPORTS-R7-LIVE-*.cmd run through setting combinations (LARP_LIVE_FILE = Larp\live.txt), -Seconds each, and logs each step's local time. larp reads the file every 250 ms; each step changes something, so each is one "live" generation in the f... |
| `live_shots.py` | live_shots.py &lt;new folder> &lt;seconds after start> &lt;seconds each> NAME=v[,NAME=v] ... : sets each line of switches in turn in live-dive.txt and takes a picture before the next (12/27). |
| `lives.py` | Streamed memory's life beside the reads (12/26): who throws out what is loaded again. usage: lives.py [reads file] [from s] [to s] |
| `llc_threads.py` | Per-thread DRAM traffic from an xperf trace with "-pmc LLCMisses,LLCReference CSWITCH": each Pmc event comes right before the CSwitch with the same timestamp and holds that CPU's running counts; the difference from the CPU's previous ones belongs to the run th... |
| `locked.py` | What locked (shared) writes cost in our exe (12/25): samples on each lock/xchg instruction and the one after it (they skid), by source line. |
| `locked_static.py` | What locked (shared) writes cost in our exe (12/25): samples on each lock/xchg instruction and the one after it (they skid), by source line. |
| `long_frames.py` | What long frames spend their time on that normal ones do not (12/25). The chain of work behind each frame's present is walked back |
| `long_read.py` | Frames of 50 ms and more in a flight, by what our renderer was at (12/30). usage: py -3.11 -I long_read.py &lt;victory.log> [...] From the lines "frame N took X ms ... all threads together:" of the log (the longest of each few seconds); needs LARP_LOG=info. |
| `long_task.py` | 12/27: the runs of one job of the title's (samples of 1 ms with its name in the stack, one behind the other on a thread): how long, how many side by side, and what the long ones do. |
| `long_waits.py` | Single long waits on threads a frame can need (12/25): every sleep over N ms with a frame of ours in its stack, by the call it sleeps in and |
| `look.sh` | look.sh &lt;row> &lt;tag> &lt;sheet folder name> [seconds until the picture]: one flight over the spot, one listed frame, the game's log beside it |
| `look_1ms.ps1` | 12/25: is a job worker's 1 ms look worth it (lk2 untraced, lk1 traced), and what the long frame at the start waits for (sg1). Packs last. |
| `look_abc.ps1` | 12/25: drives one after another on a track with pictures beside, for a look by eye. usage: look_abc.ps1 -Order a,b,c -Tag tag [-Track t] |
| `look_def.ps1` | 12/25: distant trees: play build at 720p and 960p inside, then the fixed quick build with the card check, on the day street. |
| `look_original.ps1` | 12/25: the original Vodka (no changes, no switches of ours) on a track with pictures beside. Runs as bin\larp-134-v6.exe with the usual cache, as every drive. usage: look_original.ps1 -Tag tag [-Track t] [-Scale performance] |
| `loop_blocks.py` | What the blocks loaded over and over hold (12/26). usage: loop_blocks.py &lt;levels.rpf> [reads file] |
| `loop_chain.py` | The one chain of work through a whole trace, walked back without stopping at frames (12/25): what it is made of, and each hand-over from |
| `lost8.py` | lost8.py [then] [now]: code lines of ours that V8 had at one commit and has nowhere at a later one, by file and by our commit. Finds what a merge took away. 12/28. |
| `low_gi_fix.py` | 12/30: the light's memory at low global illumination (after PengVIn's temporal_resolve.rs, GPL-3.0-or-later): at Low the title skips the test of the normals (its limit is 0) and leaves the likeness at 0, which throws the earlier frames away every frame. The li... |
| `lows.py` | Average, 1% and 0.1% lows of real frames (two presents each) and the longest frames, per drive (12/25). usage: lows.py &lt;tag> first drive left out; from 28 s on |
| `lows_all.py` | Average, 1% and 0.1% lows of real frames (two presents each) and the longest frames, per drive (12/25). usage: lows.py &lt;tag> first drive left out; from 28 s on |
| `main_phases.py` | The title's main thread through a frame (12/25): each place it waits at and each run between, ms a frame, and how many of the title's workers and of all |
| `make_dive_still.py` | Makes the route dive-still (camera stands over the noisy sea floor) and the row v8dlv (v8bd4 with switches from victory-cache/live-dive.txt). 12/27 |
| `make_fgpack.py` | Build to-team/fg-cpu-pack-20261202: frame generation (FSR PC + AMD FG) port for rdna3-tester's 02-12 tree + CPU-native starter. |
| `make_forms.py` | 12/29: the forms for the bench (LARP_PC_FORMS): every compute program the flights have timed, by all profiles of the translator and both wave sizes. |
| `make_v7_pack.sh` | 12/26: the programs direct drawing (LARP_DIRECT=1) uses on this PC: V7's translator, V7's hand-written shaders, and the player's screen effects left out. Usage: guard.py 400 bash make_v7_pack.sh &lt;name> [effects left out, default depth_of_field,vignette] -> hus... |
| `mcupdate_off.ps1` | Renames Windows' Intel microcode loader so the BIOS PEI turbo unlock is not overridden at boot/resume. Revert: run mcupdate_on.ps1 (renames it back), then reboot. |
| `mcupdate_on.ps1` | Revert of mcupdate_off.ps1: puts Windows' Intel microcode loader back. Run elevated, then reboot. |
| `mem_drives.ps1` | 12/25: who makes memory during a drive (two with the makers' log, one traced over the start with deep stacks) |
| `mem_makers.py` | Who makes or frees graphics memory, from switches and samples (12/25). A call is seen only if it slept or was sampled. |
| `memdump.py` | Reader for VICTORY_MEM_DUMP snapshots (frame.rs mem_dump): "VMEM", then pieces of |
| `memempty.py` | 12/28: how much of a running game's largest RAM blocks was never written (reading only, one page in 16, with rests). usage: memempty.py [least MiB] |
| `memmap.py` | 12/28: what a running game's memory is made of, reading only. usage: memmap.py [seconds between looks: 0 = one look] |
| `mesh_count.py` | 12/29: what AMD's compiler makes of mesh programs in two folders (make-pack --apart): group memory, registers, code. usage: mesh_count.py &lt;old> &lt;new> &lt;out> [n] |
| `minipack.py` | 12/26: a small pack with only the compute programs of a list, to try translator settings in seconds. usage: minipack.py &lt;pack> &lt;census.json> &lt;out.pack> [least ms] |
| `mip_frames.py` | What the texture uploads of the long frames were (12/26). usage: mip_frames.py &lt;run folder or log> [frames] |
| `miss_ours.py` | Samples of bin\\miss_at_flight.ps1 in our own exe, by function (inlined code counted where it was written) and by source line (12/24). |
| `miss_where.py` | Where the samples of bin\\miss_at_flight.ps1 fall: by module, then for one module by function and by exact instruction (12/23). |
| `mitigations_default.ps1` | Elevated. Restores the 12/04 values (FeatureSettingsOverride 0, Mask 3 = Windows' protections on). Reboot after. |
| `mitigations_off.ps1` | Elevated. Turns off Windows' CPU speculation protections (Spectre v2 / Meltdown / MDS) while keeping the microcode. Undo: mitigations_default.ps1 (sets both values back to 0 / 3 as before 12/04), then reboot. |
| `mkv4.py` | Build T8V60 V4: SB2023 ROM + new OPTIMAL defaults (NVRAM StdDefaults/IntelSetup only; failsafe = IFR defaults, untouched; PEI untouched). |
| `module_split.py` | CPU ms per frame of the game by module, from a prof_at_flight dump, and the hottest kernel/driver addresses by page. (12/24) |
| `morning_update.ps1` | Morning update (scheduled): fetch ReVIctory upstream, build it, rebase "ours" onto it, build ours, warm the shader/pipeline cache. Writes everything to @WORK@\runners\updates\update-&lt;stamp>.txt and prints that path last. Safe to rerun. Never pushes, never dele... |
| `mute-speakers.ps1` | Sets every active playback device (Windows Core Audio, IAudioEndpointVolume) to volume 0 and muted, and prints the result. No download, no module: a small C# interop compiled in memory. |
| `narrow.py` | the frame's narrow stretches: when few game threads run, who runs then, and what they do. usage: narrow.py &lt;pkl> [from s] [to s] [narrow=6] |
| `narrow_phases.py` | The stretches of a frame where the job workers have nothing to do, and what runs in them (12/24). |
| `native_merge.py` | 12/27: three-way merge of our direct renderer into Vodka Continued's (native/crates/hustler-pc); common start 31bbf880. native_merge.py &lt;out dir> prints per file: clean / clashes / ours only / theirs only |
| `native_put.py` | 12/27: puts the trial merge (cache/nm) into crates/hustler-pc of a tree: files ours took out stay out; files theirs took out and ours needs stay in. |
| `new_forms.py` | 12/26: the programs of a census that have waves to win, as the pack maker makes them now, against what they were. new_forms.py &lt;mini.pack> &lt;census.json> &lt;out dir> [least ms] |
| `next_build_test_warm_low.ps1` | community-next (community + #188 loop-exit/join-edges, #186 water LDS fix, #179 indirect-clamp ping-pong): build, test the touched crates, then warm cache-next, all at idle CPU priority. |
| `next_hsw_build_low.ps1` | community-next built for this CPU (Haswell-EP: AVX2, FMA3, BMI1/2, LZCNT, MOVBE) into target-hsw, at idle priority, beside the plain build the game may be running from. |
| `nospin_toggle.ps1` | Flips NOSPIN live for PLAY-LARP-CPUPORTS-R4-FRAMES-*.cmd runs (LARP_FSR_FG_NO_SPIN_FILE): makes and removes Larp\nospin.on every -Seconds, -Rounds times (each round: on, then off), and logs each flip's local time. larp reads the file every 250 ms; the frame lo... |
| `nvar.py` | List AMI NVAR entries in a ROM region: py -I nvar.py rom [start] [end] |
| `one_lap.sh` | One 4K lap with pictures, then what matters of its log (12/27). usage: one_lap.sh &lt;tag> &lt;row> "&lt;why>" [laps] [live switches: A=1,B=2] |
| `one_row.py` | 12/26: selections between rows of a buffer, all loaded beforehand, made one load at a selected address (DXIL text). one_row.py &lt;in.ll> [&lt;out.dxil>]: says what it finds, or writes and compiles it. |
| `one_thread.py` | 12/27: when does one thread run longest without a break, and under what. usage: one_thread.py &lt;pack> &lt;regex of a module or function> |
| `opsdiff.py` | Diff two capture ops files: shader-name sets (counts) and render-target sizes. |
| `opt_all.py` | 12/29: Microsoft's optimizer over all programs of make_forms.py's list, as the pack has them. usage: opt_all.py &lt;forms dir> &lt;out dir> |
| `opt_sweep.py` | 12/29: Microsoft's optimizer over the dearest compute programs of the pack: does the validator take it, and what does the driver's compiler make of it. |
| `or_loop.py` | 12/26: DXIL text: WaveActiveBitOr(x) as a loop that needs no vector register: the first lane with bits not yet collected is read, until no lane has any. (wave32) |
| `others.py` | CPU time by process in a kernel trace, ms a frame and threads at once. usage: others.py &lt;etl> &lt;fps> [from us] [to us] |
| `ours_flat.py` | 12/27: our own code by inclusive and own time, ms a frame. usage: ours_flat.py &lt;pkl> &lt;fps> [rows=60] |
| `ours_lines.py` | Our exe's samples (miss_at_flight.ps1 dumper text) by function and source line (12/23). |
| `ov_run.ps1` | 12/25: when tests and build are green, install the quick exe under its own name and run the trace pair, then the counting drive. |
| `over_console.py` | 12/28: what the driver really gives our programs against the console's registers: whose waves on a SIMD are fewer than there. usage: over_console.py &lt;pack> [cache-all.jsonl] |
| `overdraw.py` | 12/27: pixels of the geometry pass (five targets or more, with depth) in a written-down frame: how often the picture is covered, and by which programs. usage: overdraw.py &lt;list.txt> [width=1920 height=1088] |
| `own_callers.py` | Who calls a function of ours (12/26): inclusive samples of &lt;needle>, ms a second, by its callers, and what runs below it. usage: own_callers.py &lt;pack> &lt;needle> [rows] |
| `pace.py` | 12/27: how evenly the card finishes real frames against how evenly they are handed over (presents). usage: pace.py &lt;dxg.gz> |
| `pack_api.py` | Driver and D3D time (12/25), ms a second, by the function of ours that called. usage: pack_api.py &lt;pack> [rows] |
| `pack_compare.py` | Two packed traces side by side (12/25): CPU ms of our own exe per second of trace, inclusive and self, by function. |
| `pack_finish.sh` | 12/27: waits for three.sh's second pass, makes the sun tiles' other form over its result, checks both, then zips. Stops with a word if anything is wrong. |
| `pack_lap.py` | 12/26: the card's time by program in timed laps (ddc) with an old and a new pack, the changed programs beside the unchanged ones as a measure of the laps themselves. |
| `pack_lines.py` | Hot source lines inside functions of ours, from a pack (12/26). usage: pack_lines.py &lt;pack.pkl> &lt;exe with pdb beside> &lt;A s> &lt;B s> &lt;fps> &lt;rows> &lt;function part> [more parts] |
| `pack_mini57.py` | 12/27: the pack's two-tool recipe on only the pipelines that matter: the compute programs V7's tool refuses, the two sun-tile ones and 40 drawing pipelines. |
| `pack_modules.py` | CPU of the game by whose code runs (12/25), share of samples and ms a frame if the untraced CPU ms a frame is given. usage: pack_modules.py &lt;pack> [CPU ms a frame] |
| `pack_paths.py` | The commonest paths of ours above a top frame (12/25). usage: pack_paths.py &lt;pack> &lt;regex top> &lt;regex that must be in the stack> [depth] [rows] |
| `pack_rdna3.py` | 12/27: turns the scripts of the last tester pack (12/24) and today's tools into those of the RDNA 3 pack. Writes only into the new pack's folder. |
| `pack_same.py` | 12/26: is a program's code in a pack the plain translation (another pack's)? pack_same.py &lt;packA> &lt;packB> &lt;name pattern> |
| `pack_std.py` | Self time in library code (12/25), by the first function of ours above it, ms a second. usage: pack_std.py &lt;pack> &lt;regex of the top frame> [rows] |
| `pack_take.py` | 12/27: takes programs out of a pack of the renderer's and writes them as text too. usage: pack_take.py &lt;pack> &lt;folder> &lt;hash>… |
| `pack_test.sh` | 12/27: the tester pack from its own folder, with nothing prepared. Waits until no game and no pack maker runs. usage: pack_test.sh prepare \| drives |
| `pack_try.py` | 12/27: pairs made up here, before and after pack_values.py, for the test that draws both (render/packed.rs, HUSTLER_PACKED_TRY). usage: pack_try.py &lt;folder> |
| `pack_try.sh` | 12/26: builds the pack maker as the source stands, then every distinct form of the programs of a census in a cost range. ANYWAY=1 python scripts/behind_game.py bash scripts/pack_try.sh &lt;out dir> &lt;hours> [least ms] [most ms] |
| `pack_under.py` | What runs under a function (12/25): self time by function, ms a second. usage: pack_under.py &lt;pack> &lt;regex of the function> [rows] |
| `pack_values.py` | 12/27: pairs of a mesh and a pixel program that hand each other the same numbers in fewer values of four (render/packed.rs reads the file). |
| `pack_zip.py` | 12/27: a pack folder as &lt;folder>.zip with its sha256, then read back and compared with the folder. pack_zip.py &lt;folder> |
| `part_cost.py` | Cost of named functions with all they call, ms a second of trace and a frame (12/25). usage: part_cost.py &lt;word[,word]> &lt;pack:frames a second> ... |
| `parts.py` | A function's time split by what it calls directly, each once, down to a depth (12/26). ms a frame. usage: parts.py &lt;pack> &lt;fps> &lt;regex> [depth=2] [least=0.8] |
| `pass_cost.py` | 12/27: what the time of a pass goes to: its stretches' times against the card's own counts in them (LARP_PC_RENDER_COUNTS=1). usage: pass_cost.py &lt;file> [least targets=5] |
| `pass_cycle.py` | 12/27: the cycle of recording: from wave to wave, and where the hand-over of a late list lies in it. usage: pass_cycle.py &lt;passes> &lt;frames> |
| `pass_len.py` | Length of each run of a function on one thread, wall time, from samples (12/25). usage: pass_len.py &lt;pack> &lt;regex> [gap ms=0.6] |
| `pass_rules.py` | 12/27: may the draws of a pass change places? The depth, stencil and blend rules of the pipelines that a listing's draws have, from the list of created pipelines. usage: pass_rules.py &lt;list.txt> &lt;*.pipelines> |
| `pass_tail.py` | 12/27: what the end of a wave hangs on: for each wave the pass that ends last, back through the pass that ended just before it began (on any thread). usage: pass_tail.py &lt;passes> &lt;frames> |
| `pass_waves.py` | 12/27: the passes the title records in a frame, one by one (LARP_SUBRENDER_TIMES_FILE), in frames whose list came late and in usual ones: how long the wave takes, how full the |
| `passes_ab.py` | passes_ab.py &lt;run,run,...> &lt;run,run,...> [n]: the card's time per pass (LARP_PC_RENDER_TIMES=1) of two sets of runs of ab_interleave, mean of all their lines after the flight began, sorted by what changed. 12/28. |
| `patch_abrelease.py` | VICTORY_AB (in-run A/B phases) in release builds: `mod ab` and the guards before every ab:: call site go |
| `patch_askcount.py` | Release counters for write-watch kernel askings (watch.rs), printed on the frame lines. |
| `patch_framekeys.py` | VICTORY_KEYS frame entries (f&lt;frame>[-&lt;frame>]:&lt;key>) + VICTORY_CAPTURE_POW2 gate. |
| `patch_hotdump.py` | mem_dump: hot windows around the light structures' pointers (R375: records region > 512 MB skipped). |
| `patch_lightlog.py` | VICTORY_LIGHT_LOG=1 (diag): per frame, the title's light-list globals. Loader publishes VICTORY_TITLE_BASE. |
| `patch_slotmatch.py` | Adds VICTORY_SLOT_MATCH to draw.rs slots_text (diag): every stage of every draw, only matching ~slot lines. |
| `patch_split.py` | Port SUBMIT_SPLIT (foxhound / Biskwit d5bd9d8, GPL-3.0) into our host.rs, default off (VICTORY_SUBMIT_SPLIT=1). |
| `patch_touchlist.py` | shadow::card_dirty: read only the copies that changed (a list each copy joins when first touched) |
| `pause_where.py` | 12/27: the pauses of usual frames that nobody accounts for (handed over in time, no wait seen): between which work, how long, how often, where. usage: pause_where.py &lt;file of single frames> |
| `pause_why.py` | 12/27: why the graphics queue stood still: work handed over late by the processor, or a wait for a word or another queue. usage: pause_why.py &lt;file of single frames> [least pause ms=0.1] |
| `pauses.py` | 12/27: where the graphics queue does nothing between its lists, in usual frames and in single long ones. usage: pauses.py &lt;file of single frames> [more ms=4] |
| `pedbytes.py` | Ped-draw texture CONTENT across captures: by title memory address, the first4k/last4k hashes, |
| `pedslots.py` | Compare ped-draw texture slots between two capture ops files (guest LEONIDA_LIST_SLOTS / ours VICTORY_LIST_SLOTS). |
| `peek.py` | 12/27: the finished drives of a running sweep, one line each. usage: py -3.11 peek.py &lt;tag> |
| `pgo_full.ps1` | NOT DURING DEVELOPMENT (user, 12/25, twice): PGO comes last, when the owner says the code work is done. 12/25: profile-guided full build done so that the profile REACHES our code: training and final build from the same folder, source, target and release settin... |
| `pgo_match.ps1` | 12/25: does the profile reach our hot functions in a full build? Compiles larp-gpu alone as the full build does (one unit), with the compiler's own warnings for functions without a profile or with one of another shape. usage: pgo_match.ps1 [-Prof &lt;profdata>] |
| `pgo_names.py` | 12/25: are our hot functions named in an exe's symbols as in the profile? A name holds the crate's hash and the number of its impl |
| `pgo_quick.ps1` | Profile-guided builds of vodka077v5 with parallel units (12/24). Steps: -Step gen \| merge \| use gen: instrumented exe -> bin\larp-134-v7gen.exe (drive it with setting `gn`, which writes the raw profile at exit) merge: raw profiles -> vodka.profdata ; use: -Lto... |
| `pics.ps1` | 12/26: pictures (stills and bursts for motion) of a build before it becomes the play build. usage: pics.ps1 -Set li0 -Tag lip |
| `pics_cmp.py` | 12/29: standing pictures of two runs, traffic taken out by the median of several shots. usage: pics_cmp.py &lt;old dir> &lt;new dir> &lt;out.jpg> |
| `pix_capture.ps1` | One-frame PIX GPU capture of a running game, exported for reading without the PIX window (12/11). larp: start the game with LARP_PIX=1 (loads WinPixGpuCapturer.dll, needed for GPU captures) and LARP_PIX_MARKERS=1 (the title's own pass markers become PIX events... |
| `pix_queues.py` | Per-queue GPU busy, idle gaps between submissions, submit->start wait from a PIX timing capture (.wpix = SQLite). usage: py -I pix_queues.py &lt;capture.wpix> (main queue = the one with most submissions) |
| `pixdiff.py` | Pixel-shader draw counts per capture: which shaders draw in A but not (or much less) in B/C. |
| `place_uses.py` | 12/27: follows a context's place (ctx+0x12190) from every load through its function (llvm-objdump's text), and names each use that is not "index of the 8-byte table of a texture's record". usage: place_uses.py &lt;image> [offset hex] |
| `play_now.py` | 12/27: a play session's sensors in a few lines (ohm csv beside the log). usage: play_now.py [csv] [last n samples] |
| `play_when_ready.ps1` | 12/29: starts the play script with a new build once that build is there AND the game before it is closed. usage: play_when_ready.ps1 -Exe v8p.exe -Built &lt;file that says "&lt;name> from ..."> |
| `pmc_sample.ps1` | Elevated (12/27): samples by the processor's own counters: where instructions finish, where cycles go, where data comes from RAM. For ipc_by_function.py. |
| `pmc_threads.py` | First and second counter by thread group, and their ratio, from bin\\pmc_at_flight.ps1 (12/23). |
| `polite.py` | 12/29: runs a command at idle priority on all cores, and on the last two alone as long as a game is open (looked at every 2 s, with all it started). |
| `pool_share.py` | Are the game's job workers all busy at once, and do they share a physical core with another busy thread? (12/23) |
| `port_bc1dump.py` | Port the BC1 bake-result dump (ours capture.rs/list.rs, 12/02) into guest's capture.rs/list.rs. |
| `port_drawdump.py` | Port the per-draw target dump (ours capture.rs after_draw / save_draw_dumps, draw.rs calls) into guest. |
| `port_slotdump.py` | Slot dump (VICTORY_/LEONIDA_DUMP_SLOTS=1): every texture a listed shader's ~slot line names is saved (host copy, top |
| `pr_flights.sh` | 12/28: the flights the big PR still needs, one after the other: pictures of the new pack and of v7k on the same route and moments, then nine laps |
| `pr_flights2.sh` | 12/28: after the laps: the new pack's pictures again, now that its shaders are ready |
| `pr_have.py` | pr_have.py &lt;list.json,...> &lt;tree> [title regex]: of each open pull request of Vodka Continued, how many of its added code lines a source tree has already. 12/28. |
| `preempts.py` | Packets the card was given twice: it was taken off them (12/26). usage: preempts.py &lt;dxg.gz> [A s] [B s] |
| `presents_per_run.ps1` | Elevated: while it runs, each time $Name starts, records DXGI presents (Microsoft-Windows-DXGI) until it exits, into victory-cache\xperf\presents-&lt;Name>-&lt;start>.etl: one trace per run, for per-frame times. usage: Start-Process powershell -Verb RunAs -WindowSty... |
| `prof_analyze.py` | Per-thread CPU + wait analysis of an xperf dumper text (with -stacktimeshifting -symbols). |
| `prof_groups.py` | Profiled drives (prof_at_flight.ps1) by setting: CPU ms a frame by module, by our function, and Windows' core interrupts (12/24-25). |
| `prof_when_prison.ps1` | Waits for "RUN#&lt;N> SCENE prison" in setup-log, lets it settle, then runs profile_capture.ps1 elevated (UAC prompt). |
| `prof_when_transit.ps1` | Waits until run &lt;N>'s log shows the world (a host line with >= 1000 draws), then captures $Seconds of xperf (CPU + waits + file/disk I/O) elevated. For transit (streaming) analysis. |
| `profdata_check.py` | 12/25: do the profile's names of our hot functions carry the crate hash the build uses? usage: profdata_check.py &lt;profile names .txt> &lt;build .err log> |
| `profile_capture.ps1` | Kernel sampling + context-switch + ready-thread profile of the running game (needs admin). Usage: powershell -File profile_capture.ps1 -Name run155 -Seconds 20 [-Io] -Io adds file and disk I/O events (what the title's streaming waits on). |
| `profile_sweep.py` | Registers of programs under every optimizer profile of the layer, by rga (gfx1030). (12/24) |
| `prog_ab.py` | the card's time of single programs, by setting, over the loop's newest runs |
| `ps_pack.py` | 12/26: registers of the costliest pixel programs as a direct-drawing pack has them, each with the vertex or mesh program it ran with on the older path. ps_pack.py &lt;pack> &lt;older path's victory.log> &lt;out dir> [n] |
| `ps_profiles.py` | 12/26: pixel programs by every translator profile, registers with a made-up partner. ps_profiles.py &lt;mini.pack> &lt;out dir> &lt;hash>... |
| `ps_rank.py` | Pixel programs of a drive by card time, with registers (rga compiles each with the mesh or vertex program it ran with). (12/24) |
| `ps_reads.py` | 12/27: which entries of its tables each pixel program reads through a table's word (t252, space 1), from its code. For joined draws: a table written anew changes nothing for a |
| `ps_sweep.py` | Like profile_sweep.py for pixel programs drawn with a vertex program. (12/24) |
| `ps_who.py` | What a pixel program holds at its fullest, from RGA's listing. ps_who.py &lt;..._pixel.isa> [least span] |
| `pso_bias.py` | pso_bias.py [file.pipelines]: of every pipeline the game creates, the depth format as the engine passed it and its depth offsets. 12/28. |
| `put_quick.sh` | 12/26: the quick build goes to its fixed name, its symbols are kept, its pipelines prepared. usage: bash put_quick.sh |
| `put_quick_x.sh` | 12/26: the quick build goes to its fixed name, its symbols are kept, its pipelines prepared. usage: bash put_quick_x.sh [pack=v7k] |
| `put_v7k.sh` | 12/27: build the quick build of vodka092, keep its symbols, put it to its fixed name, prepare its pipelines. usage: bash put_v7k.sh |
| `queue_waits.py` | How long the game's queues stand at waits for a fence, by fence, and who signals it (12/26). usage: queue_waits.py &lt;...-dxg.gz> |
| `quick_again.sh` | !/bin/bash |
| `ram_drives.py` | RAM of the whole PC during drives, from the sensor files. usage: ram_drives.py &lt;name part>... |
| `rays_beside.py` | 12/27: from a written-down frame (listing with READS): what runs between the structures' builds and the first rays, and which of it touches memory the builds read or write. usage: rays_beside.py &lt;list.txt> |
| `rays_first.py` | 12/27: which work behind the builds counts as reading structures (by its program's bindings), in the order lists ran. usage: rays_first.py &lt;pack> &lt;list.txt> |
| `rays_rank.py` | 12/29: the card's ray, bounce light and reflection programs over whole runs, dearest first, and the same added up by family. usage: rays_rank.py &lt;n> &lt;run>... |
| `rd.py` | Reads bytes of the title image by rva (12/23). usage: rd.py &lt;rva hex> &lt;count of u32> [...pairs] |
| `readbench.py` | CPU a MB of reading the SSD store's records: through Windows' file cache (cold, warm) and around it (12/26). Reads only. |
| `reads.py` | What the title reads and how much of it again (12/26), from LARP_READ_LOG. usage: reads.py [file] [seconds from the start of the log to leave out] |
| `rec_cost.py` | 12/27: what recording costs, by our functions: own time (innermost frame) and time with all they call as far as the six kept frames reach. usage: rec_cost.py &lt;pack.pkl> [rows] |
| `recbench.sh` | 12/27: the recorder off the game: times one dispatch and says by function where the time goes. usage: bash recbench.sh [rounds of 2000 = 4000] [keep cells = 1] |
| `recorder_day.py` | when in the frame each recorder works: how long, and gaps, against the render thread's waits. usage: recorder_day.py &lt;pkl> &lt;fps> [from] [to] |
| `refs.py` | Functions of the title that use given globals (rip-relative). usage: py -3.11 -I refs.py &lt;rva hex> [...] |
| `refs_to.py` | Every place in the title's code that names a data address, relative or from the image's start, with its function and the instruction (12/26). usage: refs_to.py &lt;image> &lt;rva from> [bytes] |
| `reg_ends.py` | 12/26: the last registers of compiled programs: which are never used, whole-wave steps, scalar spills. reg_ends.py &lt;file.bin> ... |
| `reg_top.py` | 12/26: what the highest registers of a compiled program are used for, and how many registers hold spilled scalars. reg_top.py &lt;file.dxil> [how many of the top] |
| `regs.py` | 12/26: registers and waves that fit, of DXIL programs, with the installed AMD driver's compiler (no work on the card). |
| `relimit.py` | 12/26: adds the group-memory limit to a census.json made without it. relimit.py &lt;dir> |
| `remake_text.py` | Cheap values read again far below made again there behind a hidden nought (prototype of remade.rs, on DXIL text with names, see one_row.names). |
| `report.sh` | Everything about a new trace against an old one, all at once (12/26). usage: report.sh &lt;old pack> &lt;fps> &lt;new pack> &lt;fps> &lt;regex of the function> &lt;exe with its pdb, of the new pack> |
| `residency_len.py` | How long each residency_update of the engine ran (12/26). usage: residency_len.py &lt;pack.pkl> [pack...] |
| `rest_gap.py` | 12/27: the main queue's stillness behind the ray builds, frame by frame: when the first ray list was ready, when the builds began and ended. usage: rest_gap.py &lt;dxg.gz> |
| `rga_one_pair.py` | Debug: compile one mesh+pixel pair with rga and print what it says. |
| `rga_pipes.py` | Registers our translated graphics pipelines take on the RX 6800 (gfx1030): |
| `rga_regs.py` | Registers our translated shaders take on the RX 6800 (gfx1030), by AMD's |
| `rga_why.py` | 12/26: why does AMD's compiler refuse a program? usage: rga_why.py &lt;hash> ... (idle priority, no card needed) |
| `rgp_match.py` | Which of our saved shaders the heaviest-register pipelines of an RGP |
| `rgp_queues.py` | Per-queue submission timing from an RGP (RDF) capture: for each D3D12 |
| `rgp_regs.py` | Registers of every pipeline in an RGP capture, from the code objects' |
| `rt_builds.py` | Ray-tracing structures built, by kind and size (12/26), from LARP_RT_BUILD_LOG=400000. usage: rt_builds.py &lt;victory.log> &lt;fps> [last seconds=40] |
| `rt_calls.py` | Who asks for ray-tracing structures and copies (12/26), from LARP_RT_BUILD_LOG=400000 on a build with the call log. usage: rt_calls.py &lt;victory.log> [last seconds=40] |
| `rt_reuse.py` | Could an unpacked structure be a copy of the quick build made before it? (12/26) usage: rt_reuse.py &lt;victory.log of lbm> [last s=40] |
| `rt_twins.py` | Meshes whose ray-tracing structure is built twice, by the caller that queued the quick one (12/26). usage: rt_twins.py &lt;victory.log of lbm> [last s=40] |
| `rt_why.py` | Why a quick ray-tracing build was made although a prebuilt one comes too (12/26). usage: rt_why.py &lt;victory.log of lbm> [last s=40] |
| `run_compare.py` | Medians of per-second stats lines over a run (skipping the first N seconds), for comparing runs. |
| `run_ends.py` | 12/27: what ended the runs of joined draws, for each value of a live switch: per 1,000 draws, from the counters in a log. usage: run_ends.py &lt;victory.txt> &lt;switch> |
| `run_larp_cpuports.ps1` | Launched by PLAY-LARP-CPUPORTS-*.cmd: puts the cpu-ports build in as Larp\bin\larp.exe (1.3.1 stays as larp-131.exe; PLAY-LARP-131-SERIESS-1080P.cmd's runs then use this build too: copy larp-131.exe back over larp.exe to return), runs Series S, snapshots the l... |
| `run_sort.py` | 12/27: how many calls and changes of pipeline are left if a mesh draw may join an earlier run of its kind instead of only the last one. From a listing (list.txt). A draw's kind: programs, |
| `runs_read.py` | Joined draws by a live switch: what each window of frames added. usage: runs_read.py &lt;run> &lt;live log> |
| `same_code.py` | Names addresses of an exe whose PDB is gone, by finding the same code in a build that has one. (12/23) |
| `same_engine.py` | 12/27: do two queues of the game's share one engine of the card? For each queue: how long its work was in line though nothing of its own ran, and who ran on the other queues meanwhile; |
| `same_inputs.py` | 12/28: for the test both_forms_write_the_same: what each program is bound to (class, space, slot, kind), and all its scenes in one file. usage: same_inputs.py &lt;hash> &lt;old folder> &lt;new folder> |
| `scene_fps.py` | fps by scene in flights over the same route with different tools (12/30): scenes are parted where the camera jumps. usage: py -3.11 -I scene_fps.py &lt;ticks file> &lt;run folder> &lt;ticks file> &lt;run folder> |
| `selfk.py` | Self time per innermost victory function for one named thread, and for kernel-leaf samples the |
| `session.py` | 12/27: ONE start of the game, many laps of the same route, a switch turned between two laps (LARP_PC_LIVE, render/live.rs). About 60 s a lap in place of 101, and both |
| `sh_say.py` | Sums the shader byte test's lines of a bench tag. usage: py -3 -I sh_say.py &lt;tag> |
| `shader_night.sh` | 12/26: builds the pack maker with the change under test, then the sweeps, costliest programs first; idle, last core while the game is open. |
| `sharing.py` | who sits beside whom on a core, and how often a whole core was free at that moment. usage: sharing.py &lt;pkl> [from] [to] |
| `shots_when_ready.ps1` | 12/25: pictures of a drive from the moment its shaders are ready ("startup queue drained" in its log). usage: shots_when_ready.ps1 -Out &lt;folder> |
| `show_ps.py` | 12/27: the code of programs of a pack as text. usage: show_ps.py &lt;pack> &lt;stage> &lt;out folder> &lt;hash>… |
| `sibling.py` | 12/27: while a recording thread works, what runs on the other half of its core? (two threads of a core share it: each gets about 60%.) usage: sibling.py &lt;pack.pkl> &lt;from s> &lt;to s> [more from to ...] |
| `side_queues.py` | 12/27: what each queue of the card's does a real frame, when in the frame, and how the main queue fares under it. usage: side_queues.py &lt;dxg.gz> |
| `sleep_place.py` | 12/27: where in the card's frame the engine's sleep ends, and how long from there to the hand-over of the next frame's list; in late frames and usual ones. usage: sleep_place.py &lt;frames> &lt;passes> |
| `sleeps_of.py` | Every sleep of one thread in a window, with its whole own stack and who woke it (12/26). usage: sleeps_of.py &lt;pack.pkl> &lt;tid> &lt;A s> &lt;B s> [least ms=0.3] [frames=14] |
| `slotcmp.py` | Compare slot dumps (frame-&lt;n>-slot-&lt;label>-WxH-fF.{bc,raw}) of two captures by label: per label the content hashes. |
| `slotpair.py` | Side-by-side sheet of slot dumps: rows = captures (cap:frameA,frameB), cols = labels. BC .bc decoded, f28 .raw RGBA8. |
| `slow_fit.py` | 12/27: slow stretches (three frames each, for a line may hold two frames' work) and the price of structures by what they were made of. usage: slow_fit.py &lt;file> |
| `slow_frames.py` | 12/27: what is different in the slow frames of a trace, by the card's queues. Real frames, cut at the ray structures' builds. usage: slow_frames.py &lt;dxg.gz> |
| `slow_in_trace.py` | The slow frames of a drive inside its trace (12/26): what the submitting threads run and wait for, against ordinary frames. |
| `slow_kinds.py` | 12/27: what the slow frames of a drive are made of, from the renderer's file of single frames (LARP_PC_RENDER_TIMES_FILE). |
| `slow_places.py` | 12/27: are the slow frames of laps at the same places of the route (heavy scenes) or anywhere (interruptions)? Real frames: pairs of presents. usage: slow_places.py &lt;benchmarks folder> [more] |
| `smt_cost.py` | 12/27: what a busy second thread on the same core costs: instructions a cycle of the game's threads, apart by whether the other hardware thread of the core ran something |
| `smt_use.py` | how threads spread over the cores and their second threads, and whether anybody who is ready has to wait. usage: smt_use.py &lt;pkl> [from s] [to s] |
| `solve.py` | solve.py: helper to solve clashes from a script. from solve import each; fn(i, theirs_HEAD, ours_V7) -> text or None; the words 'H','V','HV','VH' work too. |
| `some_regs.py` | 12/26: registers of some programs out of a pack, against the census. some_regs.py &lt;pack> &lt;census.json> &lt;out dir> &lt;hash start>... |
| `sort_window.py` | 12/27: calls and changes of pipeline left if only draws with one set of depth/stencil rules, one behind the other and at most N of them, are sorted by pipeline (and joined when all else is the same too). |
| `sound_cost.py` | What sound costs (12/26): ms a second and a real frame, by thread and by function, of samples with a sound function anywhere on the stack or on a sound thread. |
| `spike_diff.py` | 12/27: what one thread does (and sleeps in) during a stretch, against the rest, ms a second. usage: spike_diff.py &lt;pack> &lt;tid> &lt;from s> &lt;to s> [rows] |
| `spike_kinds.py` | 12/27: what the card does more of in single long frames than in the frames around them (file of single frames as of 12/27 08:40: each line has one frame's own work). usage: spike_kinds.py &lt;file> [more ms than around=4] |
| `spike_packets.py` | 12/27: which of the main queue's packets take longer in single long real frames. A frame begins with the packet that follows the frame's last (cut at the longest regular packet pattern: the packets of a |
| `spike_trace.py` | 12/27: single long real frames of a trace against those around: what each queue does in them and how much of it lies over the main queue's work; other processes too. Cut at every second present. |
| `spill_all.py` | 12/28: registers and spills of EVERY compute program of a pack, the largest first, with the installed driver's compiler (no work on the card). |
| `spill_cache.py` | 12/28: registers and spills of EVERY pipeline AMD's driver has compiled for the game, out of the driver's own cache on disk (reading only; no driver, no compiling: may run beside a game). |
| `spill_cure.py` | 12/28: every translator profile, both wave sizes and some switches for programs that spill, by the installed driver. usage: spill_cure.py &lt;out dir> &lt;hash>... |
| `spill_forms.sh` | 12/28: what the installed driver makes of forms of some programs. spill_forms.sh &lt;folder of folders made by make-pack --apart> &lt;hash,hash...> |
| `spill_rank.py` | Ranks a drive's programs by card time beside registers (rga, gfx1030) and the console's own count. (12/24) |
| `spill_rank_direct.py` | 12/26: for a TIMED LAP OF DIRECT DRAWING (cs=... lines), with the title's names. usage: spill_rank_direct.py &lt;victory.log> &lt;shaders-v7> &lt;bin/shader-replace-v7> &lt;out dir> [n] |
| `spill_switches.py` | 12/28: all switches of the translator, each alone, on programs that spill. usage: spill_switches.py &lt;out dir> &lt;hash,hash> [profile...] |
| `spill_who.py` | 12/28: which programs of a pack spill, by what the driver really compiled for the game (tools/spillcache reads its cache in seconds). usage: spill_who.py &lt;pack>[,&lt;folder of .dxil that run instead>...] [cache-all.jsonl] |
| `spincorr.py` | Which thread events come right before a spinning thread stops spinning (xperf dumper text). Streaming. |
| `splice_pack.py` | 12/26: a copy of a pack in which only the listed compute programs are another pack's; every other byte stays. splice_pack.py &lt;base.pack> &lt;from.pack> &lt;choice file> &lt;out.pack> |
| `split_by_caller.py` | CPU spent inside the graphics driver and D3D12, by the function of ours (or the title's) that called, from a stack dump. (12/24) |
| `split_fn.py` | What one function's time is (12/25): inclusive below it, self, callers, ms a second. usage: split_fn.py &lt;pack> &lt;regex> [...] |
| `src_lines.py` | Samples of one of our functions by source line (12/26): the line in the function itself, and the innermost inlined place; and the hottest instructions. |
| `stack_under.py` | CPU of one process under a frame (substring), from an `xperf -a dumper -symbols` text: leaf functions, threads, and the callers. (12/24) |
| `stand_cmp.py` | 12/29: the card's time at standing places, by setting. usage: stand_cmp.py &lt;run>=&lt;setting> ... (runs with LARP_PC_RENDER_EVERY=60 LARP_PC_RENDER_TIMES_NAMED=900) |
| `start_skip.py` | The skip at the start of the drive: every run's real frames over a limit in the first seconds after the camera begins to move. |
| `starved.py` | What runs while the title's job workers find their queue empty (12/25): moments with at most K of its workers on a job, by who else runs then, what the |
| `starved_jobs.py` | The jobs that hold the title's queue empty (12/25). Episodes with at most K workers on a job (gaps under 60 us joined): where the main thread stands, which |
| `starved_waits.py` | While the title's job workers starve (at most K run): what every other thread of the game is at - running, or asleep where (12/25). |
| `steps_read.py` | the step the game was given against the time its picture was seen |
| `still_look.py` | 12/27: does a switch change what stands still, or make it flicker? From still_run.py's recording. For each stop: the middle picture of each 2 s piece (median of its frames); places where one with the switch the |
| `still_run.py` | 12/27: ONE start on still-check: the screen is recorded while a live switch goes on and off every 2 s. Writes shots/&lt;tag>.mkv (its time is seconds since the start noted in logs/still-&lt;tag>.json) and the |
| `still_switch.py` | 12/29: reads (never writes) the running game's switch that keeps the last picture of the world. usage: still_switch.py &lt;pid> &lt;title base, hex> [seconds] |
| `still_track.py` | 12/27: a route that stops: the first 24 s of fast-drive-short with four stops of 10 s, at noon and at night. Writes tracks/zones/still-check.toml and prints the stops. usage: still_track.py |
| `stops_read.py` | What the long pictures of a play session were made of (12/30). usage: py -3.11 -I stops_read.py &lt;log> [...] From the lines "the picture stood still": the first cause named is the largest. |
| `stops_time.py` | When the stops of a play session came (12/30): by ten minutes, and in clusters. usage: py -3.11 -I stops_time.py &lt;log> [...] |
| `streak_scan.py` | 12/26: which saved pictures have the black/white column streaks. streak_scan.py &lt;folder>... (columns: columns of 100+ pure black/white pixels ending within the picture) |
| `streaks.py` | 12/26: the black and white streaks of a broken picture, in render pixels. streaks.py &lt;picture>... |
| `stream.py` | Streaming-log analyzer (VICTORY_DSTORAGE_LOG). Usage: py stream.py runNN [window_s=10] |
| `streamdiff.py` | Which logged numbers separate fast-transit runs from slow ones. |
| `stretch.py` | The stretches with the first group full and the second out (12/26): how the runs in them were come by (from the line: put matched; or handed on), how often the |
| `summarize.py` | Run-end summary: one table-ready block per run. Usage: py summarize.py 144 |
| `swap_when_closed.ps1` | 12/29: puts a finished full build into V8's manual.ps1 as soon as no game runs. usage: swap_when_closed.ps1 -New v8j -Old v8i -Text "&lt;what is new>" |
| `sweep_best.py` | 12/26: what the sweep found, against the old pack and against what the translator makes now. sweep_best.py &lt;census.json> &lt;new.json> &lt;sweep dir> |
| `sweep_regs.py` | 12/26: every translator profile and both wave sizes for the programs whose registers keep waves out, compiled with the installed driver. Costliest first; can be stopped and goes on where it was. |
| `symexp.py` | Names ntdll/KernelBase/kernel32 addresses by their nearest export (system DLLs share their base across |
| `symlight.py` | Names the frames of R378's 'light watch hit' lines: victory+0x.. via llvm-symbolizer |
| `symoff.py` | py symoff.py EXE OFFSET... : function name (+disp) at module offsets, via dbghelp + the exe's pdb. |
| `sys_stacks.py` | What Windows' own threads did in a stacks_at_flight.ps1 trace: CPU by second, and the stacks of the busy seconds (12/24). |
| `tdis.py` | Disassemble a stretch of the title: tdis.py &lt;rva> &lt;bytes> ... (12/26). Names larp's known places. |
| `terrain_ps.py` | 12/27: pixel programs that are drawn with the ground's mesh programs (names with 'Terrain'), from the list of created pipelines. usage: terrain_ps.py &lt;*.pipelines> [out.txt] |
| `thin_moments.py` | What runs while at most N of the title's job workers do (12/25): self time by function, and the tree under one function. |
| `thread_cpu.ps1` | Per-thread CPU of a process over N seconds (reads thread times twice). Usage: thread_cpu.ps1 -ProcessId &lt;pid> [-Seconds 3] [-Top 16] |
| `thread_day.py` | what one thread does with a frame: runs, and sleeps by the title's place it sleeps at. usage: thread_day.py &lt;pkl> &lt;fps> &lt;tid> [from] [to] [rows] |
| `thread_in.py` | What one thread spends inside chosen functions over a whole recording: running (samples) and asleep (12/26). |
| `thread_incl.py` | One thread's own time by function, inclusive, ms per frame, and how long each visit to a function lasts (12/24). |
| `thread_states.py` | How each busy game thread spends its time, and what waking it costs (12/24). |
| `thread_waits.py` | What one thread waits for (12/24): each time it is off a processor, by the thread that woke it and the code it waited in. |
| `threadcpu.py` | Where one thread's CPU goes, from an xperf dumper text (SampledProfile with stacks). Streaming. |
| `threadmon.py` | Per-thread CPU (with thread names) + GPU engine sampler for a running victory.exe. |
| `timeline_frame.py` | One or more frames as text: what each group of threads did per half millisecond (12/24). usage: timeline_frame.py &lt;pack> &lt;start ms> &lt;length ms> |
| `timeline_json.py` | Per-frame-line timeline extractor: python timeline_json.py runA runB ... > out.json |
| `title_callers.py` | The title's code that leads to one of our functions (12/25): return addresses as rvas, innermost first. usage: title_callers.py &lt;pack> &lt;regex of ours> [depth=5] [rows=25] |
| `title_calls.py` | Who calls (or jumps to, or takes the address of) a title function (12/26). usage: title_calls.py &lt;rva> ... |
| `title_cost.py` | The title's own time by function (12/25), ms a second of trace, self and inclusive. usage: title_cost.py &lt;title image> &lt;pack> &lt;most> [rva ...] |
| `title_fn.py` | A whole function of the title with its samples beside each instruction, ms a frame (12/26). usage: title_fn.py &lt;image> &lt;pack> &lt;fps> &lt;rva hex> [...] |
| `title_funcs.py` | CPU ms per game frame by the game's own functions (from the image's exception table). (12/23) |
| `title_hot.py` | 12/27: a function of the title with the samples on each instruction. usage: title_hot.py &lt;pack> &lt;fps> &lt;rva> [least % shown with context=0 all] |
| `title_lines.py` | Where in one function of the title the samples lie, and in what it calls (12/25). usage: title_lines.py &lt;pack> &lt;start hex> &lt;end hex> [base hex] |
| `title_refs.py` | Who in the title touches an address: rip-relative operands into [rva, rva+len) (12/26). usage: title_refs.py &lt;image> &lt;rva>[:len] ... |
| `title_spots.py` | 12/27: the hottest single instructions of the title, and by blocks of 64 bytes inside given functions. usage: title_spots.py &lt;pack> &lt;fps> [rva from:to ...] |
| `title_these.py` | 12/27: what named functions of the title cost here: own time and with all they call, ms a frame. usage: title_these.py &lt;pack> &lt;fps> &lt;rva hex,...> [top n: the title's dearest functions by own time] |
| `title_top.py` | The title's functions by their own time, with all below them, and who calls them: ms a frame (12/26). usage: title_top.py &lt;image> &lt;pack> &lt;fps> [rows] |
| `titlebase.py` | The address the title's image had in the newest runs (it moves at each start of Windows); TBASE=&lt;hex> for an older trace. |
| `titlewait.py` | What the title's threads wait on, from an xperf dumper text (-symbols -stacktimeshifting, |
| `tlprep.py` | Preparing profile from a VICTORY_TIMELINE recording (Chrome trace json). |
| `top_callers.py` | Who calls a function of ours, over the samples that lie in it (12/25): CPU ms a frame by the callers above it. |
| `top_fn.py` | CPU ms a frame by function of our exe (named) and by module, with RAM trips beside it, from prof_at_flight + miss_at_flight dumps (12/24). |
| `top_ins.py` | Hot instructions of one of our functions, with disassembly around them (12/24). usage: py -3.11 -I top_ins.py &lt;vodka.exe with pdb> &lt;fps> &lt;prof.txt> &lt;func end> [rows=14] [context=6] |
| `top_lines.py` | CPU ms a frame by source line inside some of our functions (12/24). usage: py -3.11 -I top_lines.py &lt;vodka.exe with pdb> &lt;fps> &lt;prof.txt> &lt;rows> &lt;func> [func ...] |
| `top_own.py` | Our exe's functions by self time (12/25), ms a second, with library time given to the caller of ours. usage: top_own.py &lt;pack> [rows] |
| `tpeek.py` | The title's data as its file has it: tpeek.py &lt;rva> [count] ... as hex, int and float (12/26) |
| `trace_at_start.ps1` | Elevated (12/25): for each run label in turn, a CPU + GPU queue trace round the START of its flight: from $Delay s into the 14 s warm-up on, $Seconds s long. trace_at_flight.ps1 begins 14 s into the flight and never sees it. |
| `trace_drives.ps1` | 12/25: one traced drive per setting, packed with deep stacks, etl deleted. usage: trace_drives.ps1 -Order sh0,sod -Tag cp3 -Pdb &lt;folder of the exe's pdb> |
| `trace_jobs.py` | 12/29: the processor's ms a frame out of a trace of the loop (work/logs/*.trace): by own code, by job (innermost named function of ours), by thread, and how many threads work at once. |
| `trace_pack.py` | Packs an `xperf -symbols -a dumper` text (stdin) into a small pickle for critical_path.py: switches, readies, samples with |
| `trace_pack_fast.py` | trace_pack.py on all cores (12/26): the trace is cut in time slices, each unpacked by an xperf and a reader of its own, then joined. |
| `trace_pack_old_20261225.py` | Packs an `xperf -symbols -a dumper` text (stdin) into a small pickle for critical_path.py: switches, readies, samples with |
| `trace_run.ps1` | Elevated helper: waits for victory.exe, then records two WPR traces (CPU + GPU profiles, file mode). Usage (elevated): trace_run.ps1 -Run run206 [-LoadFrom 60 -LoadTo 120 -SteadyFrom 200 -SteadyTo 225] |
| `traced_ab.ps1` | 12/25: drives with the profiler on in every one, then what got cheaper and what dearer by setting. The way to judge an idea. .\traced_ab.ps1 -Order tr0,rjw,rjw,tr0 -Tag rr1 -Exe D:\...\pdb-xxx\vodka.exe -Base tr0 |
| `tree.py` | Time below one function as a tree, ms a frame (12/26). usage: tree.py &lt;pack> &lt;fps> &lt;regex of the root> [least ms] [depth] |
| `try.sh` | One idea, start to finish, each step guarded: build + tests together, install, one drive, reports. Stops at the first thing wrong. usage: try.sh &lt;setting> &lt;tag> [track] normal: 100 s + the drive (short 95 s, long 225 s, plus ~15 s start) |
| `try_hlsl.py` | 12/26: registers of HLSL variants of a hand-written program. try_hlsl.py &lt;file.hlsl> ... |
| `turn_plan.py` | The plan of a turn of the title's main thread, from LARP_JOB_LOG (12/27): when it waits, what it hands out itself, when each kind of job runs (middle over the turns, ms from the |
| `turns_frames.py` | 12/29: as turns_read.py, by the frames alone (for flights without the card's marks, LARP_PC_RENDER_TIMES=0): ms a real frame, on against off, neighbours in time. Same boot as the flight. |
| `turns_read.py` | 12/29: a live switch turned while standing (live-turns.ps1): the card's time and the frame's, on against off, neighbours in time. usage: turns_read.py &lt;run> &lt;live log> [names at most] |
| `twins.py` | How long each group of threads runs with its core's other half busy, and with whom (12/26). usage: twins.py &lt;pack> &lt;fps> |
| `two.py` | Two packs side by side: ms a frame of the given functions, own or with all below, and the whole by module (12/26). usage: two.py &lt;a.pkl> &lt;fps a> &lt;b.pkl> &lt;fps b> |
| `under.py` | what runs under a function, as a tree by inclusive time, plus how long its stretches are. usage: under.py &lt;pkl> &lt;regex root> [min percent=3] [max depth=9] [from s] [to s] |
| `units_read.py` | How full the card's units were over a recorded frame. usage: units_read.py &lt;u-n.txt>… [--rows 40] |
| `unmarked.py` | 12/27: views picked by a number that can differ from pixel to pixel, without the mark that says so (dxc -dumpbin text). usage: unmarked.py &lt;file.ll>… |
| `v8.sh` | 12/27: V8, compile check or tests. usage: bash v8.sh check [package...] \| test &lt;package> [filter] (idle, last two cores while somebody plays; ALL=1: all cores) |
| `v8_standalone.py` | 12/27 (user): each build stands alone; only measuring tools are outside. Gives PrivateBuildV8 files of its own in place of links into V6 and Hustler's folder. |
| `v8card.sh` | 12/27: a test or measurement of the direct renderer that uses the card. Only while nobody plays. usage: bash v8card.sh &lt;filter> [more test options] |
| `v8d.sh` | 12/27: V8, compile check or tests. usage: bash v8.sh check [package...] \| test &lt;package> [filter] (idle, last two cores while somebody plays; ALL=1: all cores) |
| `v8f_check.sh` | 1 first start of v8f (compiles about 4,700 more pipelines once), over the sea; 2 the wall with the crane's shadow; 3 laps v8f against v8d, the older renderer of v8f; 4 one traced drive at a small picture for the processor's waits. |
| `v8full.sh` | 12/27: V8 as it is played: fat LTO, one unit, this processor, no PGO. usage: bash v8full.sh &lt;name> (idle, last two cores while somebody plays; ALL=1: all cores but four). Result: PrivateBuildV8/bin/&lt;name>.exe 12/30: a build folder for each tree: cargo names th... |
| `v8native.sh` | 12/27: tests of Vodka Continued's own native/ renderer, for our PR branches (worktree prs/native). usage: bash v8native.sh &lt;package> [filter] [test options] Tests with the card only while nobody plays. |
| `v8native_build.sh` | v8native_build.sh &lt;ref> &lt;name>: Vodka Continued's own native renderer (native/apps/game) of a branch, optimized, no LTO, idle priority. Result: PrivateBuildV8\cache\native-exe\&lt;name>.exe. 12/28 |
| `v8quick.sh` | 12/27: V8 to judge a batch by: optimized, no LTO, this processor. usage: bash v8quick.sh &lt;name> (tree prs/direct; all cores but two; ALL=0: the last two only). Result: PrivateBuildV6/bin/larp-134-&lt;name>.exe 12/30: a build folder for each tree: cargo names the ... |
| `v8test.sh` | 12/27: V8, tests of several packages, built as the play build is (this processor's instructions), then run at the same time. usage: bash v8test.sh [package...] ALL=1: all cores 12/30: a build folder for each tree: cargo names the parts by their place INSIDE a ... |
| `va_pics.ps1` | 12/26: pictures and long drives of v7va (va0) before it becomes the play build |
| `values_unread.py` | 12/27: what the mesh programs of the geometry pass hand on and what the pixel programs behind them read, by draws, threads and triangles of a written-down frame. |
| `volume-zero-keys.ps1` | Takes the system volume to 0 with the keyboard's volume-down key (VK_VOLUME_DOWN, 2% a press), as a person would: works where Core Audio endpoints cannot be listed from this process. |
| `wait_enders.py` | for each place a thread sleeps at: which thread ended the sleep and what that one was doing around then (its samples within 0.4 ms before). usage: wait_enders.py &lt;pkl> &lt;fps> &lt;tid> [from] [to] [rows] |
| `wait_step.py` | Sleeps until a guarded step ends (no polling): wait_step.py &lt;text of its guard command> [most seconds=570] |
| `wait_tail.py` | The main thread's waits frame by frame, not their mean (12/26): turn length, wait, and the worst turns. usage: wait_tail.py &lt;jobs.bin> [...] |
| `wait_width.py` | how many job workers and recorders run while the main thread sleeps at each of its places, in the order of the frame. usage: wait_width.py &lt;pkl> &lt;fps> &lt;main tid> [from] [to] |
| `wait_width_rec.py` | how many job workers and recorders run while the main thread sleeps at each of its places, in the order of the frame. usage: wait_width.py &lt;pkl> &lt;fps> &lt;main tid> [from] [to] |
| `wake_worth.py` | What each wake of the game's threads was worth. Reads `xperf -a dumper -symbols` text on stdin (streaming). |
| `warm-close-watch.ps1` | Waits for larp to finish making its pipelines (the log's "every queued one is made"), then closes it cleanly (WM_SYSCOMMAND/SC_CLOSE, as Alt+F4) once its CPU use stays under $Below percent of the whole machine for $Seconds seconds in a row. Writes what it saw ... |
| `warm_ours.ps1` | Translate shaders + warm used pipelines for ours, into @DATA@ (as the PLAY-REVICTORY-OURS launchers). |
| `warm_seriess.ps1` | Re-translate every shader and pre-make the used pipelines for the Series S stats launcher's cache folders (after an upstream merge that changed the shader translator). 2026-12-04. "victory shaders" needs the game folder (read only). |
| `warm_then_laps.sh` | 12/27: compiles a build's driver shaders at the menu, then drives. usage: bash warm_then_laps.sh &lt;exe in bin> &lt;tag> &lt;setting,...> "&lt;why>" |
| `watch_drive.sh` | Waits for a drive by its game process, not by a time (12/26). One line per thing that happens; ends with the batch. usage: watch_drive.sh &lt;output file of the batch> &lt;text that ends it> |
| `who_calls.py` | who calls a function, by the nearest named callers. usage: who_calls.py &lt;pkl> &lt;fps> &lt;regex>[,&lt;regex>...] [rows=12] [depth=2] |
| `who_is_here.ps1` | 12/26: seconds since the last key or mouse, the program in front, and whether a game is open |
| `who_lives.py` | 12/26: at an instruction of a compiled program: every register alive, who wrote it and who reads it next. who_lives.py &lt;file.bin> &lt;instruction number> [least distance] |
| `whole.py` | The whole game by thread kind and module, and our exe's functions by their own and inclusive time, CPU ms a frame (12/26). |
| `why_cb.py` | 12/27: for the pixel programs of a written-down frame: what would have to go into a joined draw's row for them, by draws. usage: why_cb.py &lt;pack> &lt;list.txt> |
| `why_split.py` | 12/27: neighbouring mesh draws of a written-down frame with the same programs: what is another for the second one, and whether the PIXEL program reads it. |
| `widen_tiles.py` | widen_tiles.py &lt;pack> &lt;out folder>: the programs of a pack that read the lighting tile list in the old layout (x 8 bits, y from bit 8) made to read the wide one |
| `window_cpu.py` | What all threads of the game did in a time window of a trace, beside a quiet one (12/26): CPU by thread, own functions, and sleeps by stack. |
| `windows_by.py` | Windows' share of the game's CPU (12/26), ms a second, by the outermost thing asked of it and by who asked. usage: windows_by.py &lt;pack> [rows] |
| `woken_by.py` | whom threads with this in their sleeping stacks wake, and what those were asleep in. usage: woken_by.py &lt;pkl> &lt;fps> &lt;regex> [from s] [to s] |
| `xl_variant.sh` | Optional TRANSLATE=&lt;exe> picks another translate_dir build. |
| `xperf_at_world.ps1` | Elevated: waits for $Log to show the world (a 5 s line over 500 draws), then $Delay s more, then a $Seconds s CPU trace with xperf_capture.ps1 named $Name. For A/B runs: the same moment in each run. |
| `xperf_blocked.py` | For chosen threads: time off CPU (switch out -> next switch in), by the stack where the wait returns |
| `xperf_callees.py` | For one thread in an xperf dumper text: which frames sit directly under (callees of) a given |
| `xperf_callees_of.py` | CPU ms per game frame under one function, by the function it had called (12/23), for threads named PREFIX. |
| `xperf_callers.py` | One process's CPU samples from an `xperf -a dumper -symbols` text: for each function named |
| `xperf_capture.ps1` | Elevated: 20 s kernel trace (CPU samples 1 kHz + context switches with stacks) + DxgKrnl GPU queue events. |
| `xperf_compare_funcs.py` | Cores spent (inclusive: anywhere on the sampled stack) in chosen functions, for one process, |
| `xperf_contention.py` | Where one process's threads wait and burn time, from an `xperf -a dumper -symbols` text: |
| `xperf_cpus.py` | victory.exe samples per logical processor (share of that processor, 20 s trace) and in all. |
| `xperf_frame_cost.py` | CPU ms per game frame of one process in two `xperf -a dumper -symbols` texts, side by side (12/23): by thread name, |
| `xperf_func_threads.py` | Which threads spend samples in a function (inclusive), for one process, from an xperf dumper text. |
| `xperf_gpuwork.py` | GPU busy from DxgKrnl GpuWork events in an xperf dumper text: per context and in all (union), |
| `xperf_hot.ps1` | ETW CPU sampling of the running game (no pause): waits $Delay s, records $Secs s of 1 kHz stack samples, then dumps the trace as text for scripts\xperf_hot.py. Needs elevation (kernel logger). |
| `xperf_hot.py` | Reads an `xperf -a dumper` text dump (scripts/xperf_hot.ps1) for victory.exe: per-thread |
| `xperf_hot_larp.py` | Reads an `xperf -a dumper` text dump (scripts/xperf_hot.ps1) for larp.exe: per-thread |
| `xperf_lines.py` | Self samples of chosen functions by source line: PCs of the process's samples whose |
| `xperf_llc.ps1` | Elevated: memory-traffic trace without extra drivers. The CPU's own LLC miss/reference counters, read by xperf at every context switch (exact per-thread totals). Then dumps text and runs llc_threads.py. (-pmcprofile sampling fails on this box, likely Hyper-V.) |
| `xperf_long_calls.py` | Functions that hold a `larp-list` thread for several samples in a row although they are rare overall (12/23). |
| `xperf_named.py` | victory.exe CPU per thread with thread names (last field of T-DCStart/T-Start), from an xperf |
| `xperf_named_larp.py` | larp.exe CPU per thread with thread names (last field of T-DCStart/T-Start), from an xperf |
| `xperf_percore_cs.py` | Per logical CPU: share of samples in one process; and its context switches in / per second, from an xperf dumper text. |
| `xperf_ranges.py` | Per thread: share of samples whose stack holds a victory.exe offset in each named range. |
| `xperf_serial.py` | Where a process runs serially: running intervals per thread from CSwitch (in/out), the time spent at |
| `xperf_stacks_named.py` | Per-thread CPU of one process from an `xperf -a dumper -symbols` text, using the symbol names |
| `xperf_threadmap.py` | Per thread of one process: CPU (samples), wait time (CSwitch WaitTime of switch-ins), the top self frame, |
| `xperf_threads.py` | Per thread of victory.exe in an xperf dumper text: samples and the commonest innermost victory.exe |
| `xperf_threads_larp.py` | Per thread of larp.exe in an xperf dumper text: samples and the commonest innermost larp.exe |
| `xperf_tid.py` | One thread of victory.exe in an xperf dumper text: self by module, and the commonest victory.exe |
| `xperf_tidtree.py` | One thread's CPU samples: top self frames and top inclusive larp.exe functions, and callers |
| `xperf_title_hot.py` | Hottest places in the title's own code, from the SampledProfile lines of a dump (12/23). |
| `xperf_tree.py` | One process's CPU samples from an `xperf -a dumper -symbols` text: for each function named |
| `xperf_wait_overlap.py` | While the submit threads wait inside a function (its CSwitch-in stack holds PATTERN), how many of the `larp-list` threads run? (12/23) |
| `xperf_waits.py` | Where one process's threads wait, by time: CSwitch events whose new thread is in the process, |
| `xperf_wakelat.py` | Wake-up cost of one process's threads: for each wait that ends (CSwitch in with WaitTime), the wait's |
| `xref.sh` | Lines of the title image's disassembly matching a regex, 30 parts at a time (12/23). usage: xref.sh &lt;extended regex> (addresses are 0x140000000 + rva) |
| `xstacks.py` | Parses "xperf -a dumper -symbols" SampledProfile + Stack lines -> per-sample stacks for victory.exe. |
| `yield_to_game.ps1` | yield_to_game.ps1 &lt;minutes>: while a build of ours runs: once a game is open, every compiler process goes to the last two cores (threads 32-35), idle priority. Ends with the build or after the time. 12/28 |
| `zone_diff.py` | Card time per zone of two drives' logs, last 9 blocks. usage: zone_diff.py &lt;logA> &lt;logB> [~regex] |

## tools/measure/dxilcmp, for one run (1)

`cmp_d894.cpp`

## tools/measure/judge (1)

| tool | what it does |
|---|---|
| `improve_here.py` | Automated improvement loop: tries one change at a time on the same drive, keeps what helps, stacks it, goes on. |

## tools/measure, for one run (381)

`addtl173.py`, `addtl173b.py`, `an135.py`, `an142.py`, `an143.py`, `an144.py`, `an146.py`, `anx.py`, `atlas_drive.ps1`, `atlassheet.ps1`, `awk129.ps1`, `bisect1.py`, `bisect3.py`, `burycheck.ps1`, `cardclk.py`, `cbvband.py`, `cbvband2.py`, `cen168.py`, `chain_94_103.ps1`, `chain_ab286.ps1`, `chain_ab286b.ps1`, `chain_phone_368_369.sh`, `chain_phone_370_371.sh`, `chain_phone_372_373.sh`, `chain_phone_374_375.sh`, `chain_phone_376_377.sh`, `chain_phone_378.sh`, `chain_phone_379.sh`, `chain_phone_380_381.sh`, `chain_phone_382.sh`, `chain_phone_383.sh`, `chain_r234.ps1`, `chain_r243.ps1`, `chain_r300.ps1`, `chain_r301.ps1`, `chain_r302.ps1`, `chain_r303.ps1`, `chain_r307.ps1`, `chain_r308.ps1`, `chain_r309.ps1`, `chain_r310.ps1`, `chain_r311.ps1`, `chain_r312.ps1`, `chain_r313.ps1`, `chain_r314.ps1`, `chain_r314b.ps1`, `chain_r315.ps1`, `chain_r316.ps1`, `chain_r317.ps1`, `chain_r318.ps1`, `chain_r319.ps1`, `chain_r320.ps1`, `chain_r321.ps1`, `chain_r322.ps1`, `chain_r323.ps1`, `chain_r324.ps1`, `chain_r325.ps1`, `chain_r325b.ps1`, `chain_r326.ps1`, `check1.ps1`, `checkcbv.py`, `checkgap.py`, `checkpool.py`, `checkpool2.py`, `checkpool3.py`, `checktwins.py`, `chk132.ps1`, `chk137.ps1`, `chk137b.ps1`, `chk138.ps1`, `chk169.py`, `chk170.py`, `chk173.py`, `cmp170174.py`, `cmpdrop.py`, `cmpfsr.py`, `cmpuse.py`, `crash167.py`, `diffenv.py`, `e136.ps1`, `e173.py`, `edit_heap_ahead.py`, `edit_layer.py`, `edit_patch.py`, `edit_sort.py`, `edit_sort2.py`, `edit_sort3.py`, `edit_sort_test.py`, `env171.py`, `envdiff.py`, `excl173.py`, `excl173c.py`, `fix143.py`, `fix146.py`, `fix166.py`, `fix166b.py`, `fixenc.py`, `fixkeys173.py`, `fixlabel.py`, `fnrange.py`, `full_v792.ps1`, `full_v7df.ps1`, `full_v7dg.ps1`, `full_v7dh.ps1`, `full_v7di.ps1`, `full_v7dp.ps1`, `full_v7ea.ps1`, `full_v7fe.ps1`, `full_v7li.ps1`, `full_v7tq.ps1`, `full_v7uq.ps1`, `full_v7ur.ps1`, `full_v7va.ps1`, `fx.py`, `gapdecomp.py`, `gate8.py`, `gen104.py`, `gen106.py`, `gen108.py`, `gen109.py`, `gen110.py`, `gen111.py`, `gen111b.py`, `gen112.py`, `gen112b.py`, `gen113.py`, `gen114.py`, `gen115.py`, `gen116.py`, `gen116b.py`, `gen286.py`, `gen314.py`, `gen315.py`, `gen316.py`, `gen317.py`, `gen318.py`, `gen319.py`, `gen320.py`, `gen7375.py`, `gen77.py`, `gen7879.py`, `gen8182.py`, `gen83.py`, `gen84.py`, `gen85.py`, `gen86.py`, `gen87.py`, `gen88.py`, `gen89.py`, `gen90b.py`, `gen91.py`, `gen92.py`, `gen93.py`, `gen94b.py`, `gen_ab286.py`, `gen_old104.py`, `gen_r230.py`, `gen_r231.py`, `gen_r234_235.py`, `gen_r336.py`, `gen_r337.py`, `gen_r338.py`, `gen_r339.py`, `gen_r340.py`, `gen_r341.py`, `gen_r342.py`, `gen_r343.py`, `gen_r346.py`, `gpufree.ps1`, `gpufree.py`, `gpusnap.ps1`, `gpustate.ps1`, `jobs173.py`, `join173.py`, `join173b.py`, `keycheck.ps1`, `keycheck2.ps1`, `keys_window.ps1`, `killcheck.ps1`, `killrun.ps1`, `layercost.py`, `lightdiff2.py`, `line_long.py`, `listpack.ps1`, `log142.py`, `log145b.py`, `log188.py`, `log191.py`, `log192.py`, `log218.py`, `log219.py`, `log221.py`, `log223.py`, `log228.py`, `log230.py`, `log233.py`, `logr181.py`, `logr182.py`, `logr183.py`, `logr184.py`, `logr185.py`, `logr186.py`, `logr187.py`, `logr189.py`, `logr193.py`, `man163.py`, `metrics_direct.py`, `missing188.py`, `mk144.py`, `mk145.py`, `mk145b.py`, `mk146.py`, `mk164.py`, `mk165.py`, `mk166.py`, `mtimes.ps1`, `or_try.py`, `overlap173.py`, `overlap173b.py`, `pack163.py`, `pack_suntiles.py`, `pack_suntiles_out.py`, `packzip.ps1`, `padcheck.ps1`, `padcheck2.ps1`, `padcheck3.ps1`, `pb141.py`, `pe.py`, `peek146.py`, `peek146b.py`, `peek177.py`, `peek177b.py`, `peek177c.py`, `perframe.py`, `pidcheck.ps1`, `pkgcheck.ps1`, `pkgfix.ps1`, `pkgrefresh.ps1`, `port7x3.py`, `port7x4.py`, `prep145.py`, `prep167.py`, `prep168.py`, `prep169.py`, `prep170.py`, `prep171.py`, `prep172.py`, `prep172b.py`, `prep173.py`, `prep173b.py`, `prep173c.py`, `prep174.py`, `prep175.py`, `prep176.py`, `prep177.py`, `prep178.py`, `prep179.py`, `prep180.py`, `prep183.py`, `prep185.py`, `prep186.py`, `prep187.py`, `prep188.py`, `prep189.py`, `prep190.py`, `prep191.py`, `prep192.py`, `prep70.py`, `prio.py`, `profile_sweep_names.py`, `push_burst.ps1`, `push_enter.ps1`, `q2trans.py`, `queue188.py`, `queue189.py`, `queue189b.py`, `queue190.py`, `r104done.ps1`, `r104peek.ps1`, `r104status.ps1`, `r106done.ps1`, `r107check.ps1`, `r136scenes.ps1`, `read163.py`, `recover71.py`, `ref142.py`, `scan173.py`, `scan180.py`, `scan180b.py`, `scan181.py`, `scan182.py`, `scan184.py`, `scanN.py`, `scanmem.py`, `screen_gaps.py`, `seqcheck.ps1`, `shots.ps1`, `shots_proc.ps1`, `site168.py`, `site168b.py`, `slow144.py`, `snap_delay.ps1`, `solve3.py`, `spec_3327_warm.ps1`, `spill_best.py`, `split145.py`, `split145b.py`, `split172.py`, `staged168.py`, `stagepack.ps1`, `stat143.py`, `step_sim.py`, `steps_more.py`, `suitefail.py`, `suitefail2.py`, `suitefull.py`, `suitet8.py`, `syscall173.py`, `tally166.py`, `tally166b.py`, `th171.py`, `th171b.py`, `th171c.py`, `threadsnap.py`, `tickcalls.py`, `ticks_read.py`, `tl142.py`, `tl143.py`, `tl144.py`, `tl145.py`, `tl173.py`, `tl173b.py`, `tlcheck.ps1`, `tlevt.py`, `tlobj.py`, `tlod.py`, `tlsub.py`, `trel.py`, `trigger_dump.ps1`, `us144.py`, `us146.py`, `usageloop.ps1`, `v128.ps1`, `v131.ps1`, `v131b.ps1`, `v132.ps1`, `v133.ps1`, `v134.ps1`, `v134b.ps1`, `v135.ps1`, `v136.ps1`, `v136b.ps1`, `v137.ps1`, `v137b.ps1`, `v138.ps1`, `v138b.ps1`, `v138c.ps1`, `v140.ps1`, `v140b.ps1`, `v140c.ps1`, `v141.ps1`, `v141b.ps1`, `v141c.ps1`, `v141d.ps1`, `v142.ps1`, `v146.py`, `v8env.sh`, `verify125.ps1`, `verify94.py`, `verify_all.py`, `vram_sampler.ps1`, `vramtable.py`, `waits73.py`, `watchonly.py`, `wc163.py`, `wccmp.py`, `window171.py`, `xperf_analyze.ps1`, `zip163.py`, `zipcheck.ps1`, `ziplist.py`

## tools/packs (1)

| tool | what it does |
|---|---|
| `add_programs.py` | 12/29: a copy of a pack with programs added that it does not have (a small pack's rows). The old file is only read. Every old program is checked to be byte for byte what it was. |
