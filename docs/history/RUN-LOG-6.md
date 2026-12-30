## 2026-12-27 12:06 - Full build v7dp (878a1ca1, BF9CE7B1, fat LTO, one unit, native, no PGO, 11 min, 0 memory errors); sorted draws looked at in motion and by day
- **Flicker check q56** (one start, `scripts/still_track.py`, `still_run.py`, `still_look.py`): eight stops of 10 s, noon and night, `LARP_PC_SORT` 0 and 64 by turns every 2 s, screen recorded. There and back from one picture to the next at the stops: sorted lower in seven of eight. Places that differ from both neighbouring pieces: median 3,286 sorted, 3,452 not, of 881,100: cars, wind in trees, clouds; no still surface. **Passes.** Noon pictures clean. No error in the log; draws left out 5,140 (q53 4,698, q55 4,582).
- Mistake in the check, mended: `ffmpeg -ss` counts from the recording's first picture, so the first reading compared pieces 48 s too late.

### 2026-12-27 12:15 local: session q57, 4 laps in one start (written by session.py), setting dp4c, run 20261227T151123Z-f46b3286: 4K: the full build (fat LTO, one unit, no PGO) against the quick one of the same source: full
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | full | 33.5 | 28.6 | 26.9 | 37.2 | 0 | 369 | 28.4 | 29.8 | handing the picture over 8, buffers 4, memory from Windows 2 |
| 2 | full | 33.6 | 29.5 | 29.0 | 34.5 | 0 | 381 | 28.1 | 29.6 |  |
| 3 | full | 33.7 | 28.6 | 24.6 | 40.6 | 0 | 389 | 28.1 | 29.7 |  |
| 4 | full | 33.6 | 27.4 | 22.8 | 43.9 | 0 | 396 | 28.3 | 29.8 |  |
- **full** (LARP_FG_PATCHES=0; 4 laps): fps 33.60, 1% 28.5, 0.1% 25.8, longest 39.1 (worst 43.9), >50 0, CPU 384 ms, card 28.23 + 1.52 ms

### 2026-12-27 12:16 local: session q58, 0 laps in one start (written by session.py), setting dq4c, run 20261227T151602Z-347bf8a2: 4K: the full build (fat LTO, one unit, no PGO) against the quick one of the same source: quick
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|

### 2026-12-27 12:28 local: session q59, 4 laps in one start (written by session.py), setting dq4c, run 20261227T152354Z-bf091d8f: 4K: the quick build of the full build's source (q58 again, whose start lost the card)
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | quick | 33.2 | 27.1 | 25.1 | 39.8 | 0 | 405 | 28.2 | 30.0 |  |
| 2 | quick | 33.3 | 27.6 | 25.6 | 39.0 | 0 | 408 | 28.4 | 30.0 |  |
| 3 | quick | 33.4 | 27.3 | 25.7 | 38.9 | 0 | 396 | 28.5 | 30.2 |  |
| 4 | quick | 33.1 | 26.1 | 24.1 | 41.5 | 0 | 414 | 28.4 | 30.2 |  |
- **quick** (LARP_FG_PATCHES=0; 4 laps): fps 33.26, 1% 27.0, 0.1% 25.1, longest 39.8 (worst 41.5), >50 0, CPU 406 ms, card 28.35 + 1.76 ms

## 2026-12-27 12:35 - Fat LTO against the quick build at 4K; play build switched to v7dp; one start lost the card
- **Fat LTO still helps a little** (q57, q59; one start each, same source and settings, 2.30 GHz, three laps each without the first): 33.63 against 33.27 real fps, 1% 28.5 against 27.0, 0.1% 25.5 and 25.1, longest frame 39.7 and 39.8 ms, CPU 389 against 406 ms a frame, card 28.2 against 28.4 ms. One start each, so what differs from start to start is in it.
- **q58 lost the card** (quick build 94ee46d2): 32 s after the start, seven seconds after the last sign of life while entering the world; 0x887A0006, "no address it could not read", 1,843 draws had been held back by then. One in nine starts since sorted draws; q2 lost it the same way before them. Cause not known. The full build has the same source.
- **Play build is v7dp** (manual.ps1; `-Old` = v7tq, `-Sort 0` = draws as they come; before: `@WORK@/old\manual-before-v7dp-20261227.ps1`). Its pipelines were ready; warm.ps1 was stopped, as the owner was playing in its window. Never start warm.ps1 while the owner is at the PC without telling them: it closes the game by itself.
- **User's session 12:17** (saved whole: `@WORK@\saved-setups\v7dp-20261227-1217`): 51 to 52 real fps at 720p inside, 142 W, Compute 0 at 10%, Compute 1 at 21%. These fit our structures' queue and Intel's generation; the game's own async passes were off (9 contexts, no `vodka::lent` line; q48 with them had 12).

## 2026-12-27 12:35 - User's game at 7 fps: my helper had held Windows Explorer to the last core
- Seen: 7 real fps, card 0%, processor 4%. The game ran at Idle priority on threads 34 and 35 only (affinity C00000000), inherited: Explorer -> PowerShell -> manual.ps1 -> game. 34 programs were held so, some since they were started on 12/21.
- **Cause (by reading `behind_game.py`, not caught in the act):** it finds its children by their parent's number alone. A process whose parent ended long ago counts as a child once Windows gives that number to one of ours. And what outlived the script was never let go.
- Not touched by it: every test lap and the owner's session of 12:17, as those were started from my shell.
- **Mended:** all 34 have their cores and priority back; `behind_game.py` wants a child younger than its parent and lets everything go at its end; `manual.ps1` takes all cores and Normal priority itself, tested from a parent as limited as Explorer was. Before: `@WORK@/old\behind_game-before-20261227.py`, `manual-before-cores-20261227.ps1`.

## 2026-12-27 12:40 - One or two compute queues in the sensors: the same work
- User's two sessions with v7dp, 1280x720 to 2560x1440, medians of the readings with 3D over 90% (`v7-manual-*-ohm.csv`): 12:17 (55 readings) 3D 97.8, Compute 0 10.0, Compute 1 20.8, together 30.7%, 142 W, 2,210 MHz; 12:30 after its cores were given back (27 readings) 3D 97.6, Compute 0 29.7, Compute 1 0.0, together 29.7%, 141 W, 2,214 MHz. About 52 real fps in both by log or overlay; scenes not the same.
- So async was not off in the second: both kinds of work showed on one engine. Who picks the engine (driver or Windows) was not looked at. The title's own async passes ran in neither (no `vodka::lent` line; the 12:30 log is at level warn, so that alone does not prove it there, but manual.ps1 does not set the switch).

### 2026-12-27 12:47 local: session q60, 0 laps in one start (written by session.py), setting dq4g, run 20261227T154518Z-e95fba13: 4K: the title's own async compute, traced: which task holds the line
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|

### 2026-12-27 12:52 local: session q61, 1 laps in one start (written by session.py), setting dq4g, run 20261227T155039Z-985fc7e5: 4K: the title's own async compute, traced: which task holds the line
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | async | 30.2 | 17.1 | 8.9 | 112.8 | 6 | 446 | 28.4 | 33.2 | making textures 779, buffers 737, asleep until the card was so far 494 |
- **async** (LARP_FG_PATCHES=0; 1 laps): fps 30.25, 1% 17.1, 0.1% 8.9, longest 112.8 (worst 112.8), >50 6, CPU 446 ms, card 28.40 + 4.78 ms

## 2026-12-27 13:00 - What holds the title's own async compute: it stands in line behind Intel's frame generation, on the same engine of the card (q60, q61, traced)
- **q61** (quick build v7dq, dq4g, one lap, traced: not for speed): the graphics queue waits 2.27 ms a frame for the title's async lists; in 1.48 of that none of those lists runs (q50 without a trace: 2.28 and 1.48).
- **The trace** (`holes_async.py`, `same_engine.py`): 81 holes of 2.5 ms and more in 370 frames, median 6.5 ms, 1.30 ms a frame. The pattern: an async packet given to Windows 20 ms before is with the card, does not get on while ONE packet of 6.2 ms of another queue runs, and is done 0.3 to 0.7 ms after that one ends; the graphics queue waits for it. That other queue is Intel's by its length, its place at the frame's beginning and the queue behind it that shows the picture; its name is not in the trace.
- **Engines by the sensors:** without the title's async all compute is on Compute 0 (q53, q55, q57, q59: 37%, Compute 1 at 0). With it 30 and 7% (q50, q61): some of its four queues still share Compute 0 with Intel's. The owner's 12:17 session had 10 and 21%, with the same exe and script: who picks the engine, and by what, is not known.
- **So the strict order of the tasks is not the main cause** (what I had supposed at 10:36). Without the title's async nothing waits for that engine: nothing to win there in the play build (51.7 against about 52 fps with two engines and one).
- **Next, not begun:** off the game, which queues share an engine (order of making, priority); then Intel's queue on an engine by itself. At most the 1.4 ms the async takes off the graphics queue.
- `side_queues.py`'s "running" means handed to the card, not at work: two queues that overlap there may still share an engine. `frames-q51.txt` is a copy of q50's: not to be used.

## 2026-12-27 13:00 - The card was lost in 4 of 72 direct starts today, two of them before sorted draws
- 04:24 (q2, lists split), 08:32 (q24, third lap), 12:16 (q58, entering the world), 12:46 (q60, first lap). All 0x887A0006, no address, nothing in Windows' log. 2 of about 58 starts before `LARP_PC_SORT`, 2 of 14 since: too few to blame it, and it is not the only cause. The record of commands (`LARP_D3D12_DRED=1`) was on in none of them.

## 2026-12-27 13:30 - Vodka Continued read; PR draft written, nothing posted
- **Vodka Continued** (`git.gtahub.st/ClemEsBot1/vodka-continued`, main 8d539d40, 1.1.2; source in `runners\vodka-continued`, depth 1) has Hustler's renderer as `native/` since 12/26, off by default, refused on RX 6000. The same crate `hustler-pc` as ours; joined and sorted draws, structures beside, known buffers and live switches are not in it. None of ten of our commits applies as it stands.
- **Draft:** `PR-DRAFT-vodka-continued.md`: a proposal as an issue (their rules: one problem a PR, large changes agreed first), then PRs one by one. First: answers to queries on Radeon (4fc86083), wrong in their `transfer.rs` line 955 too. NOT offered: 3f6f7b2f (black and white patches), which mends a change of our own.
- **A lead for our lost card:** their PR 444 leaves out rays into structures not built yet on AMD, and their issue 525 (RX 9060 XT, hung at the first frame of the world) logs dispatches over structures nothing has built just before. Ours says `work left out: rays may not go through its structure` in each of the four lost starts, and in good ones as well. To be compared.
- Videos of the owner: Leonida Files 12/27 (reports: RX 6700 XT about 28 to 32 real fps; direct drawing in Tequila, larp-more-better and Darner) and Undocumented Behavior 12/27 (Take-Two's letter to one developer, date 12/28; Darner's native renderer 45 against 38 fps, +18%).

## 2026-12-27 13:15 - Shader files for RDNA 3: V7's pack maker alone leaves 57 programs out
- `make-pack` of V7 alone refuses 52 programs that trace rays and 5 more, on rdna3 as it would on rdna2: our own v7k has them from its base, made on 12/26 by Hustler-AMD's pack maker (`hustler\run\bin\make-pack-2.exe` with `amd-choice.txt`, `hustler\next.sh`). The tester pack does the same two passes now. A pack made with V7's alone would draw without them.

## 2026-12-27 13:25 - Dark squares on sunlit ground (user's picture, 4K, 2x upscaling): likely cause found, cure prepared, NOT tested in the game
- **Picture:** squares of 32 x 32 screen pixels on one grid (edges at x = 687, 719, 751, 879, 911; y = 295, 327, 359, 391, 423): 16 x 16 pixels of the game's own picture, along the soft edge of the sun's shadow.
- **Likely cause:** `2f03a2df10503cef` and `9991e29feaa26e3e` sort such tiles into lit, dark and edge. In the form with promoted bindings they take lit tiles for dark ones, on every vendor's cards (Vodka 2206, 2436, 2516, 2565, 2571). The translating renderer always runs them unpromoted (`sun_tile_lean_compute_guard`, `larp-gpu` host.rs); direct drawing and `make-pack` never got that. `v7k.pack` has the promoted form alone. Fidelity 5652730 cured the same in the same renderer (RTX 4070; not seen on a card by them). Why the promoted form goes wrong is not known anywhere.
- `LARP_SUN_TILE_PACK` (Whiskey) is another fault and is on in ours. Vodka Continued b354d854/9c5042a5 (tried, taken back: boxes while loading) is that switch.
- **Prepared, no new exe, no new pack:** `victory-cache\rga\suntiles\tables` (both unpromoted, `LARP_PROMOTE_BINDINGS=0 make-pack --over v7k.pack --choice two.txt --apart`), `...\usual` (as in v7k). In the game: `LARP_PC_RENDER_SWAP=<folder>`; two compute pipelines are compiled anew.
- **To test, the owner away:** the same sunny place under a bridge by day, pictures with `usual`, `tables`, `usual`; then a speed lap each. If clean: into the play script, into `make-pack` as a rule for these two, and into the RDNA3 pack.
- **Correction, 13:22:** `...\usual` is NOT byte for byte what `v7k.pack` has: the same binding data (so v7k does run the promoted form), other code (made by a newer translator). So the comparison in the game is: nothing swapped, `tables`, nothing swapped; `usual` only if `tables` helps, to tell the bindings from the newer translator.

## 2026-12-27 13:36 - The card was lost while the owner played (v7dp, full build, 4K output, 33 minutes in)
- 13:36:36 local, 0x887A0006, the fifth with direct drawing today and the first long after the start (the others: entering the world or in the first laps). Texture sharpness, frame pacing and overlay had been changed in F10 before. Log and sensors kept: `@WORK@/old\crash-20261227-1335`.
- Not heat or memory: core 71 C, hot spot 83 C, 178 W, 13.0 of 16.0 GB of the card's memory, 30 GB of RAM free. Windows' log has nothing of the card. My `make-pack` ran on the last two cores then (no use of the card).
- `LARP_D3D12_DRED` was off, so nothing is known of where it stopped. `faults` (the address alone) costs next to nothing; `1` names the list and costs about 9 ms of processor time a frame. Asked the owner for `faults` in play.
- RDNA3 shader files, two-tool recipe, full run: base 27,838 programs, 0 failed, 15,035 of 15,035 sets have a root signature (V7's tool alone: 27,781, 57 failed).
- manual.ps1: `LARP_D3D12_DRED=faults` for direct drawing from the next start on (the owner's yes, 13:45). Backup `@WORK@/old\manual-before-dred-20261227.ps1`.
- **Correction, 13:50:** `faults` was ON in three of the four earlier losses (q24, q58, q60; not in q2), and each log says "no address it could not read". So those were most likely hangs, not reads of a bad address, and `faults` in play will probably say the same: it can only rule that cause out. What would tell more is the full record (`LARP_D3D12_DRED=1`: the list and the commands it was at). Told the owner; asked whether they want it in play.

## 2026-12-27 13:45 - RDNA3 test pack zipped: `to-team\vodka-v7-rdna3-20261227.zip` (sha256 beside it)
- Shader recipe proven on all of it for rdna3: 27,838 programs, 0 failed, the 57 there; sun tiles in the second form made too (`play.cmd -SunTiles`, setting `suntiles`, off by default). Every file of the zip read back and compared.
- NOT done: prepare.ps1 and a drive from beginning to end (needs the PC). README says so, with the lost card and the dark squares. The full log (`history\`) and the private source are inside.
- manual.ps1: full record (`LARP_D3D12_DRED=1`) in play until one crash is caught, the owner's yes; `-LightRecord` = faults; `-SunTiles` = the squares' cure, off. Backup `@WORK@/old\manual-before-fullrecord-20261227.ps1`.
- 12/27: the next start of the play build is with the full record AND `-SunTiles` (the owner's yes): first look at the squares' cure in the game.

## 2026-12-27 13:55 - Comparison with Vodka Continued for the PR: what there is, what is missing (the owner's question)
- Their source is here (`runners\vodka-continued`, 8d539d40), NOT built; its crates are not all here (cargo fetch needed). Their 1.1.2 release (35 MB) is not here. Original 0.9.2 is here as a quick build only (`larp-134-official-092.exe`, EFEB3290).
- **Size of our work on 0.9.2 (330ec304..878a1ca1):** 217 commits (208 under the owner's name), 507 files, +118,274/-2,611. Of that, Hustler's code as brought in (31bbf880) is 263 files, +109,386. Ours: outside Hustler's folders 301 files, +40,277/-2,611; inside them 109 files changed or added, +11,309/-1,270. About 51,600 lines in all. (Includes ports from other projects, named in the commits.)
- **Plan, once allowed:** A = their 1.1.2 as released (trained profile), B = their main built here like ours (fat LTO, no profile), C = v7dp, D = 0.9.2 built the same way. One route, 2.30 GHz, turns A B C C B A, first lap out, pictures too. Each new exe has the driver make its shaders first. Their native renderer is refused on RX 6000 by the launcher; whether `vodka-native.exe` runs by itself is not known.
- The total goes into the proposal. Each PR needs its own before and after on THEIR code.
- 14:00: downloaded with the owner's yes: their 1.1.2 (`runners\vodka-continued-1.1.2`, sha256 08af47d1 as published, unpacked in `app\`, nothing started) and the crates for their main and native sources. Building on the last two cores, idle: their main, then the original 0.9.2 (`compare_builds.ps1`, recipe of v7dp, exes to `runners\compare`).
- For the drives: each build with ITS OWN shader-replace folder and a clean environment (none of our switches), a copy of the settings, a cache folder of its own if the disk allows (20 GB free), else the usual one.

## 2026-12-27 14:10 - The squares' cure does harm; the card lost a second time in play
- **`-SunTiles` (both programs unpromoted) is WRONG in direct drawing:** dark bands from side to side over walls, columns, signs and pillars in the sun, by day at Sterling Tower (the owner's picture). Off again; the switch stays for tests only. So the unpromoted form reads something else than it should HERE: tiles are still sorted wrong, now in rows. The cause of the squares is not shown by this either way.
  To do off the game: both forms against each other on the same made-up inputs, and the bindings of the unpromoted form (views by number: `slot_entries`, `system`).
- **The RDNA3 pack has this as an option (off by default) and its guide calls it a likely cure: must be taken out or marked as wrong, and the zip made anew, before it is sent.**
- **14:07:38 the card was lost again**, 28 minutes in, in a mission. 0x887A0006; 177 W, hot spot 85 C, 14.4 of 16.0 GB of the card's memory (12.96 the time before), 26 GB of RAM free. Six in all today with direct drawing. The record was not on yet (that start was from 13:39). Kept: `@WORK@/old\crash-20261227-1407`.
- Measured in that picture (1/0.8 scale): band edges at y = 236, 262, 287, 314, 339, 366, 391, 417, 443: 25.6 picture pixels = one tile of 16 of the game's own pixels. EVERY SECOND ROW of tiles is dark. So the unpromoted form goes wrong by row (a width, a stride or a row's constant), not at random.
- Pack zip made anew without the wrong fix, 12/27: 63e26db0 (the one of 13:43, 3ac4ac20, must not be sent).

## 2026-12-27 14:25 - V8 begun on Vodka Continued; the owner plays the stable version (`manual.ps1 -Old`, v7tq, 14:14)
- `GTA6\PrivateBuildV8`: source at their main 8d539d40 (full history, 0.9.2 in it), our V7 as `v7/latest`; README.md and V8-PLAN.md there. Trial merges: main program 28 files (~86 places), native renderer 58 files (134 places).
- First PR branch `pr/native-radeon-queries` (4fc86083 on their `native/`). Nothing pushed.
- 14:26: V8: the Radeon change split into two PR branches (501ea9b6 queries, 1a3ea2d9 empty constants; compile together on their code, each alone is being checked). Merge of V7: 16 of 28 files solved, saved as WIP on `v8/merge-v7`, 55 places in 12 files left. Their main built here as our play build is: `runners\compare\vc.exe`, A8CC0104, 18 min on two cores; 0.9.2 is building.
- The owner finds the translated build (v7tq) smoother in play than direct drawing (v7dp): fits cs4 (1% 26.4 against 24.6 at 1440p). Direct drawing has to beat it on lows, not on the average, before it is the play build again.
- 14:50: both PR branches compile each by itself. V8 merge: 27 of 28 files solved (WIP on `v8/merge-v7`), 13 places in host.rs left; nothing of it has been compiled yet. Their translated renderer has `hold_freed` (freed objects wait until every list alive has ended) for lost Radeon cards: to be tried against our lost card in direct drawing too.

## 2026-12-27 14:55 - Why the translated renderer feels smoother in play: a likely cause, and a correction
- **Correction:** I had told the owner that translated beats direct on 1% lows (cs4, 12/26 17:00: 26.4 against 24.6) and that they were not compared again. They were: sweep dh, 12/27 03:25, 1440p, three each: direct 39.0 fps, 1% 27.7, against translated 37.7, 26.0.
- New `victory-cache\scripts\jitter.py` (real frames = every second present of frames.csv). dh sweep, direct dh0 / translated ta1 (ta1 with cs4's three): change from one frame to the next 1.41 / 1.61 ms; changes over 5 ms 1.3 / 4.8%; p99 31.4 / 34.2 ms. So in the drives direct drawing is the EVENER one.
- **What the drives do not have:** `frame_pacing=on`. The owner turned it on in F10 on 12/27 in the 13:03 session; it was off before, and in the drives. It is the adaptive flip controller (`larp-gpu/src/frame/framepace.rs`: finds the rate that can be held, 3% slack, no catching up). `hustler-pc` has no such thing (`render/pace.rs`: a fixed clock at the player's cap), so F10's switch does nothing in direct drawing.
- Fits the sensors: direct 13:39 3D load 97%, 172 W; translated 14:14 85%, 151 W (other scenes). A card without slack gives uneven pictures and longer delay. NOT PROVEN: no drive of either with pacing on, none of v7tq at 4K.
- The owner turned `frame_warp` off in the 14:14 session.
- "No faults in the picture" with the translated one: its two sun-tile programs run unpromoted (guard), and rays into structures nothing built are dropped on Radeon (`LARP_DROP_UNBUILT_RT`; its log names the programs).
- clang for the C parts: 1,529 -> 1,511 Mcycles a frame (1.2%), no fps (kn1, 12/24). Not the reason.
- **Next, with the PC free:** 4K, both renderers, pacing off and on (four settings, one sweep, with PresentMon). If pacing is it: the same controller for direct drawing. In V8 as well.
- 15:00: V8 merge: 28 of 28 files solved, the graphics library compiles (12 small errors: doubled names, `default_on_flag` -> their `enabled_by_default`). Their relay loop kept, our `take_ready` and its 3 tests taken out: same rule. Their fix that hands the title's fourth argument on in `lpt_exec_task` now also holds for our lent async compute (three calls).
  - Looked at again and right: `submit()` for the earlier parts of a cut list. Only a list's own close starts the idle clock (`watch_closed`, state OPEN); parts are never closed that way, new ones begin UNWATCHED: none can expire. (With `LARP_HOLD_FREED=1` such lists are never retired: more held, not wrong.)
  - No test of larp-gpu that opens the real card runs unasked (`#[ignore]`; `rrraw::energy` skipped). `victory-cache\scripts\v8.sh check|test`.
  - Comparison builds ready: `runners\compare\vc.exe` A8CC0104, `v092.exe` F7A44211 (22 min).
- The owner, on v7tq with `frame_pacing=on`: "it makes an absurd difference here in game, its buffer smooth now". So: on in every play build, on in drives that judge smoothness, and the port to direct drawing goes up in V8-PLAN.
- V8 has the pacing (v7's plus Ibn_razzi's two fixes: no stale hold after the start or a load). Vodka Continued gave it to THEIR direct renderer too (1dcbc823, same framepace.rs); adapted patch for ours: `PrivateBuildV8\prs\direct-frame-pacing.patch`, to go in after the running test round.
- 15:35: `V8-LEDGER.md` made: 5% of our lines are in Vodka Continued already, 99.5% are in V8, none of the rest is a fix. Direct renderer: first merge on `v8/direct` (ours whole in recorder, layouts, screen, clock, files_card), compiling. Both rewrote the recording of a draw: bench decides.

## 2026-12-27 15:40 - V8: tests, direct drawing merged, first full build running
- **Tests (built for this processor): 4,884 of 4,887 passed** (program 350, core 40, gpu 3,131, hle 996, shader 367). The three: a fingerprint (new value put in), the list of allowed vendor lines (one of ours missing, one stale; both corrected, last correction not run yet), and `warp_fed_prelude`: a view shorter than what the shader reads gave zeros. Cause: the TEST's memory (plain bytes) lay at an odd address; with 256-byte alignment it passes in the same build. The game's code is the same on both sides and right. Theirs has the same test: small PR.
- Direct drawing (`v8/direct`, merged in ab408471, compiles): ours as base; of theirs in: views (decoded once), address space, mapping by range, streamed pages by word, texture leavings, even picture steps (also with frame generation). Taking theirs as base failed (107 errors): they took out FSR, XeSS, frame generation, dispatches in parts, timing notes.
- Next in the recorder: their view decoder hands over the decoded buffer (`Views::raw_bytes(.., decoded)`, `draw_buffer`); our recorder does not use it yet (`raw_bytes_at` throws it away). To be measured with `recbench.sh` once the PC is free.
- Full build `v8a` (fat LTO, native, no PGO) from ab408471 running on two cores: `victory-cache\scripts\v8full.sh`.
- D: had fallen to 2.8 GB through my test builds; cleared (own output only), test builds now without incremental files and with line tables only.

## 2026-12-27 16:20 - V8 built; D: cleaned; rule: never under 30 GB
- **First full V8: `PrivateBuildV8\bin\v8a.exe` 936FCF7C, 44 MB, 21 min on two cores**, from ab408471. Not started yet: needs its own shader compile (~20 min) with the PC free.
- D: 17 -> 61 GB free. Taken out, all my own: build output of the V7 source folder (`target-nopgo`, `-dev-build`, `-dev-check`), raw traces and text dumps of 12/24-12/27 in `victory-cache\xperf` (packs `.pkl` and job recordings `.bin` kept). Benches kept in `victory-cache\bench-bin`: `recbench-v7.exe`, `tablebench-v7.exe`.
- The ~200 folders `xperf\pdb-*` of old builds went too (the owner allowed that command); kept: v7dp-BF9CE7B1, v7tq-431A8C51.
- `scripts\disk_guard.sh` in all V8 scripts, bindbench, dev; the trace script refuses under 33 GB.
- V1, V2, V3 deleted for good (the owner said yes; 766 MB; nothing used them). Their 129 old save files (12/14) copied first and compared: `@WORK@/old\saves-from-V2-V3-20261214`. D: 86 GB free.

## 2026-12-27 16:50 - V8 tests all pass; @WORK@/old sorted, not cleaned yet
- V8 at eaee9e22 (v8a plus one line of a test list): program 350 of 350, gpu 3,134 of 3,134 (13 left out by the script's filter, 95 marked ignored); core 40, hle 996, shader 367 passed in the round before, their code is unchanged since. No test has touched the card or the game.
- `@WORK@/old` (42.7 GB, 438 entries): `scripts\tocheck_clean.py` lists what is stale, 40.5 GB; deletes nothing yet, waiting for the owner's yes.

## 2026-12-27 16:35 - PC free; V8's first start; @WORK@/old cleaned
- User's session with v7tq (4K, 14:14 to 16:21): ended normally, no card loss.
- `@WORK@/old` cleaned on the owner's yes: 618 items gone, notes and scripts in one checked archive (742 files, 19.7 MB). D: 118 GB free. The live `whiskey-cache` on C: disappeared at 16:23:42 while the owner was at the PC, not by the script (it only deletes in @WORK@/old); its two copies there were therefore kept.
- Direct drawing tests that need no card: 209 of 209 pass (29dff363; one measurement test had to be told the new name of the upload heap).
- **V8's shader pack is its own**: `PrivateBuildV8\bin\shader-replace` (184 files). 14 programs of ours are retired by Vodka Continued on purpose (`retired_shaders.rs`); eight really differ, seven of them by fce3f097 "stop dark tiles in ray-traced lamp shadows" (sqrt(v) and 3/255 class bits read from the shadow atlas): a candidate for the owner's dark squares. The other 86 differ by line ends only.
- V8 cache `PrivateBuildV8\cache\game`: own pipeline lists, `dstorage`, `shaders`, `images`, `pipelines\blobs` are links into V6's cache. Never delete through them.
- Settings `v8a1` (as ta1) and `v8a4` (4K, as ta4) in ab_interleave.ps1; manual.ps1 gives any `larp-134-v8*` its pack and cache.
- 16:32 warm.ps1 started V8 (v8a, 936FCF7C) for its driver shaders.

### 2026-12-27 16:53 local: laps r1 (written by laps.py): V8 (v8a, Vodka Continued 1.1.2 with all our fixes) against the play build v7tq, the play settings, 1440p; first lap warms up
| lap | setting | fps | 1% | 0.1% | longest | >50 | CPU ms | CPU W | load | busiest | GPU W | card works | with gaps | in the long frames (ms, all threads) | run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | v8a1 | 37.0 | 22.8 | 16.3 | 61.5 | 2 | 490 | 105 | 60% | 79% | 123 | 0.0 | 0.0 |  | 19b8fb8e |
| 2 | ta1 | 37.2 | 25.7 | 21.3 | 46.9 | 0 | 481 | 103 | 56% | 77% | 122 | 0.0 | 0.0 |  | 47fa9ca3 |
| 3 | v8a1 | 37.6 | 24.5 | 18.4 | 54.3 | 1 | 468 | 102 | 56% | 80% | 123 | 0.0 | 0.0 |  | fd404641 |
| 4 | v8a1 | 37.5 | 26.0 | 15.7 | 63.5 | 1 | 474 | 102 | 55% | 78% | 122 | 0.0 | 0.0 |  | c8679304 |
| 5 | ta1 | 38.3 | 28.2 | 23.2 | 43.2 | 0 | 454 | 102 | 55% | 77% | 120 | 0.0 | 0.0 |  | a002a146 |
| 6 | ta1 | 38.0 | 26.4 | 23.2 | 43.2 | 0 | 462 | 102 | 56% | 78% | 126 | 0.0 | 0.0 |  | f2037886 |
| 7 | v8a1 | 37.6 | 26.3 | 18.3 | 54.7 | 1 | 474 | 103 | 56% | 79% | 121 | 0.0 | 0.0 |  | f05550dc |
- **v8a1** (4): fps 37.4, 1% 24.9, 0.1% 17.2, longest 58.5 (worst 63.5), CPU 476 ms, card 0.00 + 0.00 ms
- **ta1** (3): fps 37.9, 1% 26.7, 0.1% 22.5, longest 44.4 (worst 46.9), CPU 466 ms, card 0.00 + 0.00 ms

## 2026-12-27 17:05 - How many compute queues the RX 6800 works on at once (off the game, `queues_side.rs`, driver 32.0.21045.35002)
One group of 6.6 ms a queue, all let go together; ms until all are done:
- normal queues alone, 1 to 6: 6.6 6.6 6.6 6.6 13.0 13.0 -> **four at once**; the same beside a drawing queue.
- drawing + one HIGH + normal ones: the third normal one waits (13.1) -> with one HIGH queue only two normal ones run beside it. Three HIGH: no normal one at all.
- Any two queues run side by side: "two queues on one engine" (12/27 13:00) was WRONG. A queue without a place waits for a whole packet of another: the 6.2 ms of q61 are one packet of the frame generation, which we gave HIGH priority.
- So: frame generation at NORMAL priority, and no more than four compute queues busy at once (title's async, ray structures, mappings, frame generation).
- V8 against the play build (sweep r1, 1440p, 4 and 3 laps): 37.6 / 37.8 fps without the first lap, 1% low 25.6 / 26.7, 0.1% low 17.5 / 22.5; every V8 lap has one or two frames over 50 ms, the play build none. Not level yet.
- V8 brings a cache cleaner (`cache_gc.rs`, 7 days): it stopped at the folder links, 0 deleted; `LARP_CACHE_GC=0` now in all V8 settings with the shared cache.

### 2026-12-27 17:26 local: laps r2 (written by laps.py): quick V8 at 1.1.3: the title's own async compute lent the good kinds (qb), frame generation at normal priority (qn), both (qx), neither (q0); first lap warms up
| lap | setting | fps | 1% | 0.1% | longest | >50 | CPU ms | CPU W | load | busiest | GPU W | card works | with gaps | in the long frames (ms, all threads) | run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | v8q0 | 36.7 | 24.0 | 18.4 | 54.3 | 2 | 520 | 106 | 60% | 78% | 122 | 0.0 | 0.0 |  | 2e2e0927 |
| 2 | v8qx | 35.7 | 20.8 | 8.8 | 113.2 | 3 | 553 | 105 | 61% | 79% | 116 | 0.0 | 0.0 |  | 87b81f2c |
| 3 | v8qb | 36.0 | 25.3 | 18.3 | 54.7 | 2 | 539 | 104 | 61% | 79% | 121 | 0.0 | 0.0 |  | 8cd19d49 |
| 4 | v8qn | 37.0 | 26.3 | 17.7 | 56.5 | 1 | 521 | 104 | 60% | 80% | 124 | 0.0 | 0.0 |  | 3e69e8ee |
| 5 | v8q0 | 37.0 | 26.5 | 21.8 | 45.8 | 0 | 517 | 104 | 59% | 78% | 124 | 0.0 | 0.0 |  | ab09eb5c |
| 6 | v8qx | 35.8 | 26.0 | 20.1 | 49.9 | 0 | 544 | 105 | 62% | 79% | 120 | 0.0 | 0.0 |  | 30f33fef |
| 7 | v8qb | 36.1 | 26.7 | 22.2 | 45.1 | 0 | 540 | 104 | 61% | 79% | 124 | 0.0 | 0.0 |  | cefb884d |
| 8 | v8qn | 37.2 | 25.2 | 15.4 | 64.7 | 1 | 516 | 104 | 60% | 79% | 120 | 0.0 | 0.0 |  | e8168614 |
| 9 | v8qx | 36.0 | 22.9 | 18.6 | 53.6 | 3 | 538 | 104 | 61% | 79% | 120 | 0.0 | 0.0 |  | 90e8a9bc |
| 10 | v8q0 | 36.9 | 25.8 | 17.9 | 55.9 | 1 | 520 | 104 | 60% | 78% | 124 | 0.0 | 0.0 |  | 3678baee |
- **v8q0** (3): fps 36.9, 1% 25.4, 0.1% 19.4, longest 52.0 (worst 55.9), CPU 519 ms, card 0.00 + 0.00 ms
- **v8qx** (3): fps 35.9, 1% 23.2, 0.1% 15.8, longest 72.2 (worst 113.2), CPU 545 ms, card 0.00 + 0.00 ms
- **v8qb** (2): fps 36.1, 1% 26.0, 0.1% 20.2, longest 49.9 (worst 54.7), CPU 540 ms, card 0.00 + 0.00 ms
- **v8qn** (2): fps 37.1, 1% 25.7, 0.1% 16.6, longest 60.6 (worst 64.7), CPU 518 ms, card 0.00 + 0.00 ms

### 2026-12-27 17:26 - Reading of r2 (quick V8 at 1.1.3, 1440p, translating renderer): async compute still costs 1 fps
- The log confirms the switch ("dispatches go beside the drawing, 3 contexts are lent"). Without / with the good kinds: 36.9 / 36.1 fps, card 92% / 88% busy, CPU 519 / 540 ms a frame. Frame generation at normal priority: 37.1 without async, 35.9 with. So priority is not what holds it. Off in the translating renderer.
- `LARP_XEFG_QUEUE_PRIORITY=normal` alone: 37.1 against 36.9, inside the scatter.
- Open PR 444 and issue 473 of Vodka Continued: rays into a structure not built yet hang Radeons in `native/`; ours has that guard (`traces_unbuilt`). New log line names each program that gets the empty structure because the engine names none.

## 2026-12-27 17:50 - FOUND: what stops the card in direct drawing (0x887A0006) - reads where no memory is
- Card test `a_dispatch_reads_everything_the_engine_bound` loses the RX 6800 every time (driver 32.0.21045.35002). Cause there: a slot nobody bound gets the engine's empty constants (address 0, size 0); `window_short(0, 0)` calls title address 0 a valid short address; the program reads where no memory was ever laid.
- Measured by itself (`unmapped_side.rs`, `HUSTLER_CASE`): ONE read through a raw view of a tile of a reserved buffer without memory stops the card: tile never mapped, mapped to nothing, or mapped and unmapped. With memory: fine. Direct3D says such reads give zeros.
- The direct renderer (ours and Vodka Continued's `native/`) counts on zeros there in many places. V7 has the same code: likely what ended its six sessions (not proven: those logs do not name the command).
- Careful with these tests: Windows stops the PC after 5 card resets in 60 s. Leave half a minute between them.

## 2026-12-27 18:12 - The cure, and V8's direct drawing in the game for the first time
- 7e1f103c: on AMD, places without memory show a shared block of 64 MiB of zeros (`LARP_PC_GROUND`, 0: off). ea42c1cb: the engine's empty constants get no address. Each alone makes the failing card test pass; the card tests (`render::`, 379) ran without one loss.
- Price of laying it out in a window of 4 GiB: 5.4 s with one 64 KiB tile for all, 2.7 s with 2 MiB, 0.28 s with 64 MiB. The game makes 9 windows, all while loading; none in 60 s of play.
- Still failing and not from this: `the_quad_masks_program…` (another dxc), `the_engines_calls_reach…` (sizes of the frames' data by card), `an_interface_for_an_ordinary_screen…` (519 for 520).
- v8q3 (quick, 99C5A326) direct, 4K, standing indoors: 44.8 fps, median 22.4, longest 24.5 ms; pictures clean (`shots-hunt\v8q3d-4k`);
- Vodka Continued's `native/` has both holes (same code). Two people report the loss there (issue 473, PR 444's comments).

### 2026-12-27 18:24 - Reading of d1 (4K, direct drawing, first lap out)
- V8 (quick v8q3, ground on Radeon) 33.45 fps (2 laps), V7 (v7dq) 33.4 (2), CPU 391 / 394 ms a frame, card 165 / 165 W and 98% busy. Level. 1% low 26.2 / 27.5, 0.1% low 21.1 / 25.2. No loss in 8 starts.
- V8 with the title's async compute (good kinds): 32.75 fps (2), 1% low 24.4. The graphics queue works 26.8 of 29.7 ms a frame against 27.9 of 29.5: 1 ms less work, 1.3 ms more waiting.

### 2026-12-27 18:23 local: laps d1 (written by laps.py): V8's direct drawing (quick v8q3, ground on Radeon) against V7's (v7dq), 4K; db: the title's async compute with the good kinds; first lap warms up
| lap | setting | fps | 1% | 0.1% | longest | >50 | CPU ms | CPU W | load | busiest | GPU W | card works | with gaps | in the long frames (ms, all threads) | run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | v8d0 | 33.2 | 26.7 | 21.8 | 45.8 | 0 | 401 | 95 | 44% | 68% | 163 | 28.1 | 30.4 | asleep until the card was so far 111, handing the picture over 50, buffers 35 | 0ea06b9c |
| 2 | dq4 | 33.4 | 28.1 | 25.2 | 39.7 | 0 | 395 | 94 | 43% | 70% | 165 | 28.0 | 30.0 | asleep until the card was so far 58, handing the picture over 37, buffers 12 | 10504770 |
| 3 | v8d0 | 33.5 | 26.2 | 17.8 | 56.2 | 1 | 386 | 93 | 40% | 69% | 166 | 27.9 | 30.0 | making textures 661, making what is drawn into 107, asleep until the card was so far 94 | ac53d117 |
| 4 | v8db | 32.7 | 22.8 | 20.3 | 49.2 | 0 | 406 | 95 | 43% | 70% | 164 | 27.7 | 30.9 | making textures 371, handing lists over 329, buffers 62 | 041ed056 |
| 5 | dq4 | 33.4 | 26.9 | 25.1 | 39.9 | 0 | 394 | 94 | 43% | 69% | 166 | 28.1 | 30.0 | asleep until the card was so far 70, handing the picture over 12, buffers 12 | 8a5ba267 |
| 6 | v8db | 32.8 | 25.9 | 21.6 | 46.2 | 0 | 409 | 94 | 44% | 70% | 164 | 27.4 | 30.8 | asleep until the card was so far 47, making textures 33, buffers 12 | 29ec59ef |
| 7 | v8d0 | 33.4 | 26.2 | 24.3 | 41.2 | 0 | 396 | 94 | 42% | 69% | 164 | 28.0 | 29.9 | asleep until the card was so far 202, handing lists over 201, making what is drawn into 36 | f8d92ba1 |
| 8 | dq4 | 33.4 | 27.7 | 22.8 | 43.8 | 0 | 403 | 94 | 43% | 70% | 164 | 27.9 | 29.9 | asleep until the card was so far 45, buffers 19, memory from Windows 16 | 0d39763a |
- **v8d0** (3): fps 33.4, 1% 26.4, 0.1% 21.3, longest 47.7 (worst 56.2), CPU 394 ms, card 27.99 + 2.11 ms
- **dq4** (3): fps 33.4, 1% 27.6, 0.1% 24.3, longest 41.2 (worst 43.8), CPU 397 ms, card 27.99 + 1.98 ms
- **v8db** (2): fps 32.7, 1% 24.4, 0.1% 21.0, longest 47.7 (worst 49.2), CPU 407 ms, card 27.55 + 3.27 ms

## 2026-12-27 18:33 - Our PR branches on Vodka Continued 1.1.3, tested on the RX 6800 (worktree `prs\native`, nothing pushed)
- Unchanged 1.1.3: `a_dispatch_reads_everything_the_engine_bound` loses the card (0x887A0006).
- `pr/native-radeon-reads-without-memory` e03c3780: 333 of 335 card tests (`render::`) pass. Left: queries that come back as zeros (the next branch) and 519 for 520 on a bright screen (reported by others on a Radeon too).
- With `pr/native-radeon-queries` and `pr/native-empty-constants` on top: 334 of 335.
- `pr/native-empty-written-views` c8726608: 14 of 14 view tests, with a new one.

### 2026-12-27 18:51 local: session bk, 17 laps in one start, the first to warm up, not in the averages (written by session.py), setting v8db, run 20261227T213430Z-39286ef9: which kinds of the title's async compute are worth it beside the drawing (V8 direct, 4K, v8q4 1154212D): one bit of LARP_BESIDE_KINDS each
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | none | 32.9 | 17.3 | 4.1 | 243.4 | 3 | 408 | 28.2 | 30.2 | asleep until the card was so far 242, handing lists over 232, making textures 19 |
| 2 | none | 33.3 | 26.7 | 24.2 | 41.3 | 0 | 395 | 28.2 | 30.1 |  |
| 3 | b0 | 32.8 | 26.7 | 25.5 | 39.2 | 0 | 395 | 28.0 | 30.5 |  |
| 4 | b1 | 32.7 | 25.9 | 24.4 | 40.9 | 0 | 401 | 28.1 | 30.6 |  |
| 5 | b6 | 33.3 | 26.3 | 23.8 | 42.0 | 0 | 395 | 28.3 | 30.2 |  |
| 6 | b10 | 33.4 | 28.4 | 26.2 | 38.2 | 0 | 396 | 28.2 | 29.9 |  |
| 7 | b11 | 33.6 | 28.1 | 26.1 | 38.3 | 0 | 400 | 28.1 | 29.8 |  |
| 8 | b12 | 33.6 | 26.8 | 24.8 | 40.3 | 0 | 402 | 28.1 | 29.8 |  |
| 9 | b14 | 33.5 | 25.1 | 23.5 | 42.5 | 0 | 404 | 27.8 | 29.9 |  |
| 10 | b14 | 34.0 | 29.2 | 28.3 | 35.4 | 0 | 394 | 27.9 | 29.5 |  |
| 11 | b12 | 33.6 | 28.5 | 26.8 | 37.4 | 0 | 406 | 28.2 | 29.8 |  |
| 12 | b11 | 33.6 | 26.9 | 25.1 | 39.8 | 0 | 402 | 27.9 | 29.7 |  |
| 13 | b10 | 33.4 | 25.7 | 22.0 | 45.4 | 0 | 412 | 27.9 | 30.0 |  |
| 14 | b6 | 33.5 | 28.2 | 26.2 | 38.1 | 0 | 397 | 28.1 | 29.9 |  |
| 15 | b1 | 32.8 | 27.1 | 26.6 | 37.6 | 0 | 407 | 27.9 | 30.3 |  |
| 16 | b0 | 32.6 | 26.2 | 23.8 | 42.0 | 0 | 411 | 28.1 | 30.7 |  |
| 17 | none | 33.6 | 28.9 | 27.9 | 35.9 | 0 | 402 | 28.2 | 29.8 |  |
- **none** (LARP_BESIDE_KINDS=0; 2 laps): fps 33.44, 1% 27.8, 0.1% 26.0, longest 38.6 (worst 41.3), >50 0, CPU 398 ms, card 28.20 + 1.73 ms
- **b0** (LARP_BESIDE_KINDS=1; 2 laps): fps 32.73, 1% 26.4, 0.1% 24.7, longest 40.6 (worst 42.0), >50 0, CPU 403 ms, card 28.06 + 2.54 ms
- **b1** (LARP_BESIDE_KINDS=2; 2 laps): fps 32.76, 1% 26.5, 0.1% 25.5, longest 39.3 (worst 40.9), >50 0, CPU 404 ms, card 27.99 + 2.46 ms
- **b6** (LARP_BESIDE_KINDS=64; 2 laps): fps 33.41, 1% 27.3, 0.1% 25.0, longest 40.1 (worst 42.0), >50 0, CPU 396 ms, card 28.22 + 1.80 ms
- **b10** (LARP_BESIDE_KINDS=1024; 2 laps): fps 33.40, 1% 27.0, 0.1% 24.1, longest 41.8 (worst 45.4), >50 0, CPU 404 ms, card 28.06 + 1.91 ms
- **b11** (LARP_BESIDE_KINDS=2048; 2 laps): fps 33.60, 1% 27.5, 0.1% 25.6, longest 39.0 (worst 39.8), >50 0, CPU 401 ms, card 28.00 + 1.74 ms
- **b12** (LARP_BESIDE_KINDS=4096; 2 laps): fps 33.63, 1% 27.7, 0.1% 25.8, longest 38.8 (worst 40.3), >50 0, CPU 404 ms, card 28.16 + 1.63 ms
- **b14** (LARP_BESIDE_KINDS=16384; 2 laps): fps 33.72, 1% 27.1, 0.1% 25.9, longest 39.0 (worst 42.5), >50 0, CPU 399 ms, card 27.84 + 1.84 ms
- **Reading of bk (12/27 18:55):** kinds 0 and 1 cost 0.7 fps each on the RX 6800 (graphics saves 0.2 ms, waits 0.8 ms more); 6 and 10 nothing; 11, 12, 14 +0.2 to +0.3 fps each (14 takes 0.36 ms off the graphics queue). `good` = 0x5C43 (measured by Vodka Continued on NVIDIA) holds the two bad ones: that is why async compute always lost here. Next: 11+12+14 together (0x5800), and the untested 2, 3, 9, 15.

### 2026-12-27 19:13 local: session bs, 15 laps in one start, the first to warm up, not in the averages (written by session.py), setting v8db, run 20261227T215741Z-58a46876: async compute beside the drawing, stacked (V8 direct with 8 PRs, 4K, v8q5): s = kinds 11+12+14, sm = with 6 and 10, and the untested kinds alone
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | none | 33.3 | 27.3 | 24.9 | 40.2 | 0 | 393 | 28.2 | 29.9 | making textures 42, buffers 4, handing lists over 1 |
| 2 | none | 33.6 | 28.7 | 27.3 | 36.6 | 0 | 395 | 28.3 | 29.8 |  |
| 3 | s | 33.3 | 26.3 | 21.8 | 45.8 | 0 | 399 | 28.0 | 30.1 | buffers 12, making textures 10, handing lists over 1 |
| 4 | sm | 33.1 | 25.9 | 24.2 | 41.4 | 0 | 404 | 28.1 | 30.3 |  |
| 5 | b2 | 32.9 | 27.5 | 25.2 | 39.6 | 0 | 394 | 28.1 | 30.4 |  |
| 6 | b3 | 33.5 | 27.6 | 25.8 | 38.8 | 0 | 392 | 28.1 | 29.8 |  |
| 7 | b9 | 31.6 | 26.2 | 24.8 | 40.3 | 0 | 400 | 26.8 | 31.6 |  |
| 8 | b15 | 33.3 | 24.6 | 22.7 | 44.1 | 0 | 407 | 27.9 | 30.0 |  |
| 9 | b15 | 33.5 | 26.7 | 25.4 | 39.4 | 0 | 401 | 28.1 | 29.9 |  |
| 10 | b9 | 31.9 | 26.7 | 24.8 | 40.4 | 0 | 387 | 27.0 | 31.3 |  |
| 11 | b3 | 33.6 | 28.7 | 26.6 | 37.6 | 0 | 398 | 28.2 | 29.8 |  |
| 12 | b2 | 32.8 | 26.1 | 24.6 | 40.7 | 0 | 408 | 28.4 | 30.8 |  |
| 13 | sm | 33.6 | 27.5 | 23.9 | 41.9 | 0 | 399 | 27.8 | 29.6 |  |
| 14 | s | 33.6 | 28.9 | 27.6 | 36.2 | 0 | 401 | 28.0 | 29.8 |  |
| 15 | none | 33.7 | 29.2 | 27.4 | 36.5 | 0 | 402 | 28.1 | 29.6 |  |
- **none** (LARP_BESIDE_KINDS=0; 2 laps): fps 33.66, 1% 28.9, 0.1% 27.4, longest 36.6 (worst 36.6), >50 0, CPU 399 ms, card 28.16 + 1.56 ms
- **s** (LARP_BESIDE_KINDS=22528; 2 laps): fps 33.46, 1% 27.6, 0.1% 24.7, longest 41.0 (worst 45.8), >50 0, CPU 400 ms, card 28.01 + 1.92 ms
- **sm** (LARP_BESIDE_KINDS=23616; 2 laps): fps 33.34, 1% 26.7, 0.1% 24.0, longest 41.7 (worst 41.9), >50 0, CPU 401 ms, card 27.93 + 2.02 ms
- **b2** (LARP_BESIDE_KINDS=4; 2 laps): fps 32.84, 1% 26.8, 0.1% 24.9, longest 40.2 (worst 40.7), >50 0, CPU 401 ms, card 28.26 + 2.33 ms
- **b3** (LARP_BESIDE_KINDS=8; 2 laps): fps 33.55, 1% 28.2, 0.1% 26.2, longest 38.2 (worst 38.8), >50 0, CPU 395 ms, card 28.15 + 1.63 ms
- **b9** (LARP_BESIDE_KINDS=512; 2 laps): fps 31.77, 1% 26.4, 0.1% 24.8, longest 40.3 (worst 40.4), >50 0, CPU 393 ms, card 26.90 + 4.53 ms
- **b15** (LARP_BESIDE_KINDS=32768; 2 laps): fps 33.39, 1% 25.6, 0.1% 24.0, longest 41.8 (worst 44.1), >50 0, CPU 404 ms, card 27.97 + 1.99 ms
- **Reading of bs (12/27 19:14):** kinds 11+12+14 stacked: 33.46 against 33.66 without: nothing left of their single gains. Kinds 2 and 9 cost 0.8 and 1.9 fps; 9 takes 1.26 ms off the graphics queue and brings 3 ms of waiting; 3 and 15 nothing. The title's async compute stays off on the RX 6800 in both renderers. (34 laps in two starts: about 35 minutes, where single starts would have taken an hour.)

### 2026-12-27 19:59 local: laps cv (written by laps.py): Vodka Continued 1.1.3 as they build it (vc1, own settings) against full V8 (v8b 4A0BAFD0) and the V7 play build (ta1), 1440p, translating; v8bg = V8 with LARP_PRESENT_GATE=0; the first two warm up theirs
| lap | setting | fps | 1% | 0.1% | longest | >50 | CPU ms | CPU W | load | busiest | GPU W | card works | with gaps | in the long frames (ms, all threads) | run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | vc1 | 28.2 | 11.1 | 8.0 | 124.8 | 58 | 643 | 101 | 57% | 76% | 126 | 0.0 | 0.0 |  | c5c99dd5 |
| 2 | vc1 | 28.7 | 14.8 | 12.0 | 83.3 | 37 | 621 | 101 | 56% | 75% | 124 | 0.0 | 0.0 |  | 33a1d669 |
| 3 | v8b1 | 37.7 | 26.9 | 22.6 | 44.2 | 0 | 474 | 102 | 55% | 77% | 124 | 0.0 | 0.0 |  | e6d64c38 |
| 4 | ta1 | 37.7 | 25.1 | 19.3 | 51.8 | 1 | 482 | 103 | 56% | 78% | 126 | 0.0 | 0.0 |  | ad9c739b |
| 5 | v8bg | 37.0 | 24.6 | 20.3 | 49.3 | 0 | 477 | 102 | 57% | 78% | 125 | 0.0 | 0.0 |  | 50c01bd6 |
| 6 | vc1 | 28.6 | 13.9 | 8.5 | 118.2 | 30 | 608 | 101 | 54% | 74% | 129 | 0.0 | 0.0 |  | da9d874a |
| 7 | v8b1 | 37.3 | 25.3 | 21.7 | 46.0 | 0 | 476 | 102 | 55% | 79% | 122 | 0.0 | 0.0 |  | 0da43712 |
| 8 | ta1 | 38.2 | 28.6 | 25.0 | 40.0 | 0 | 464 | 102 | 55% | 76% | 125 | 0.0 | 0.0 |  | e5ae3a70 |
| 9 | v8bg | 38.0 | 26.1 | 22.9 | 43.7 | 0 | 469 | 102 | 56% | 79% | 125 | 0.0 | 0.0 |  | 4c9fab50 |
| 10 | vc1 | 28.8 | 15.4 | 12.9 | 77.6 | 36 | 617 | 100 | 55% | 76% | 127 | 0.0 | 0.0 |  | b9530a09 |
| 11 | v8b1 | 38.4 | 26.4 | 20.2 | 49.6 | 0 | 459 | 101 | 55% | 78% | 127 | 0.0 | 0.0 |  | 2a8bb014 |
- **vc1** (4): fps 28.6, 1% 13.8, 0.1% 10.3, longest 101.0 (worst 124.8), CPU 622 ms, card 0.00 + 0.00 ms
- **v8b1** (3): fps 37.8, 1% 26.2, 0.1% 21.5, longest 46.6 (worst 49.6), CPU 470 ms, card 0.00 + 0.00 ms
- **ta1** (2): fps 37.9, 1% 26.8, 0.1% 22.2, longest 45.9 (worst 51.8), CPU 473 ms, card 0.00 + 0.00 ms
- **v8bg** (2): fps 37.5, 1% 25.4, 0.1% 21.6, longest 46.5 (worst 49.3), CPU 473 ms, card 0.00 + 0.00 ms
- **Reading of cv (12/27 20:00), 1440p, translating:** Vodka Continued 1.1.3 as they build it and with its own settings 28.7 fps, 1% low 14.7, 0.1% low 11.1, 615 ms CPU a frame, 34 frames over 50 ms a lap (3 laps, first left out). V8 (v8b) 37.8 / 26.2 / 21.5 / 470 ms / 0 (3 laps). V7 play build 37.9 / 26.8 / 22.2 / 473 ms / 0.5 (2). V8's frames over 50 ms are gone. `LARP_PRESENT_GATE=0` changes nothing. Still to do before any claim: pictures of both, and what comes from settings, shaders and code.

### 2026-12-27 20:17 local: laps cw (written by laps.py): where V8's lead over Vodka Continued 1.1.3 comes from, 1440p: v8p = V8 without our settings (32 compile workers), vcs = theirs with our shaders, v8s = V8 with their shaders
| lap | setting | fps | 1% | 0.1% | longest | >50 | CPU ms | CPU W | load | busiest | GPU W | card works | with gaps | in the long frames (ms, all threads) | run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | v8p | 36.7 | 16.8 | 10.3 | 97.4 | 16 | 482 | 102 | 56% | 78% | 120 | 0.0 | 0.0 |  | dd2ab781 |
| 2 | vcs | 28.3 | 14.6 | 11.4 | 88.1 | 53 | 622 | 100 | 55% | 76% | 126 | 0.0 | 0.0 |  | 689b3658 |
| 3 | v8s | 36.8 | 25.6 | 21.0 | 47.7 | 0 | 483 | 102 | 56% | 78% | 123 | 0.0 | 0.0 |  | cefa5209 |
| 4 | v8b1 | 38.2 | 27.7 | 20.5 | 48.7 | 0 | 459 | 102 | 55% | 79% | 123 | 0.0 | 0.0 |  | 4f662a41 |
| 5 | v8s | 38.2 | 27.4 | 19.0 | 52.5 | 1 | 456 | 102 | 55% | 79% | 125 | 0.0 | 0.0 |  | 0812a702 |
| 6 | vcs | 28.7 | 14.0 | 11.5 | 87.0 | 43 | 620 | 100 | 55% | 75% | 127 | 0.0 | 0.0 |  | 84ab53dc |
| 7 | v8p | 36.2 | 16.8 | 15.0 | 66.8 | 20 | 479 | 102 | 55% | 76% | 121 | 0.0 | 0.0 |  | 84f7fd36 |
- **v8p** (2): fps 36.4, 1% 16.8, 0.1% 12.6, longest 82.1 (worst 97.4), CPU 480 ms, card 0.00 + 0.00 ms
- **vcs** (2): fps 28.5, 1% 14.3, 0.1% 11.4, longest 87.6 (worst 88.1), CPU 621 ms, card 0.00 + 0.00 ms
- **v8s** (2): fps 37.5, 1% 26.5, 0.1% 20.0, longest 50.1 (worst 52.5), CPU 469 ms, card 0.00 + 0.00 ms
- **v8b1** (1): fps 38.2, 1% 27.7, 0.1% 20.5, longest 48.7 (worst 48.7), CPU 459 ms, card 0.00 + 0.00 ms
- **Reading of cw (12/27 20:18), 1440p, 2 laps each, single settings:** where the lead over Vodka Continued 1.1.3 comes from. Theirs 28.7 fps, 1% low 14.7. Theirs with our shaders 28.5 / 14.3: the shaders give nothing measurable here. V8 without our settings 36.4 / 16.8, 480 ms CPU (theirs 615): the **code** gives +7.7 fps and most of the CPU. V8 with settings 37.8 / 26.2: the **settings** give +1.4 fps and nearly all of the 1% low (frames over 50 ms 18 -> 0 a lap). V8 with their shaders 37.5 / 26.5. So for a PR: some of these settings should be defaults; find which one carries the 1% low.
- The first cw start (20:00) was void: 8 compile workers and another shader key (LARP_CSE_LOCAL cleared); seen by the owner. ab_interleave.ps1 refuses fewer than 32 now.
- **Correction to cv and cw (12/27, asked by the owner):** `vc113.exe` is NOT the official release exe. I built it from their unchanged 1.1.3 source with cargo's release profile (fat LTO, one unit), rustc 1.98.1, WITHOUT profile-guided optimization and for plain x86-64. Their release is made with PGO, by another rustc. Part of our lead (28.7 -> 36.4 fps "code") can come from that. No claim before the official exe has flown the same route.
- **Ready to fly when the PC is free (nothing queued):** `v8n1` to `v8n4` = V8 with one group of our settings left out each (even pictures / memory / threads and lists / files), against `v8b1`: which one carries the 1% low (16.8 -> 26.2). What wins becomes a default in V8, behind a check of the card or the PC where needed.
The two of 20:20 are void as a comparison: the owner moved in one of them, and theirs has no `LARP_AUTO_ENTER` (the owner pressed Play).
- 12/27 20:35: manual.ps1 starts larp-134-v8bd.exe (V8 full, direct drawing, 4A0BAFD0) by default, crash record 'faults' as in the fast drives; -Old = v7tq as before; backup @WORK@/old\manual-before-v8bd-20261227.ps1. The owner plays it. Not committed in prs/direct: 4 KiB pages for buffers known to the card (LARP_PC_KNOWN_PAGES), tests not run yet.
- 12/27 20:36: official Vodka Continued 1.1.3 (runners\vodka-continued-1.1.3, checksum as published) downloaded with the owner's yes; settings vo1 (1440p) and vo4 (4K) fly it. Not run yet: a new exe, so the driver may compile for long at its first start (warn the owner).
- 12/27 20:40: V8 has its own bin\manual.ps1 (direct drawing; -Translated for the other way), FSR, XeSS, direct pack. Still outside: the large caches (links into V6, Hustler's cache of 8 GB): to be moved with v8_standalone.py when no game is open (it needs a fix: os.path.isjunction is not in Python 3.11; it changed nothing). v8q6 (0e.. pages) is built, not driven. 20:42: its first start failed (D3D12 folder was not beside the program; added, with SDL3.dll, winmm.dll = the guest mod, and the ini files).
- 12/27 20:44: sensors stopped after one line in direct drawing: ohm_snap held on to the short-lived helper process of the same name; fixed in V8\bin.
- **12/27 20:55, while the owner plays V8 direct (v8b, from V8\bin, since 20:42):** no error in the log so far; card 111 to 168 W, drawing engine 67 to 88%, 14.0 to 14.9 GB of its memory at 4K (near the full 16: watch), CPU 115 W. PresentMon started twice for 20 s and wrote nothing: not found out why.
- **Brought in from Vodka Continued's open PRs (v8/next 7017c012, 3,157 tests pass):** 645 and 646 (two crashes of the engine's own: a request emptied while in work; a shader freed when a graphics setting changes; bytes compared with this game's file), 654 and 661 (memory of the translating renderer). Read, not taken: 648 (rows read back go behind the frame, 0.4 ms for 9 MiB, may show old content: measure our rows first), 642 (ActivateRays once: our pack has its own version), 647, 650, 652, 656, 657, 663 (not ours or logs only).
- Not checked: whether 645 and 646 also belong into the translating renderer (the mistakes are the engine's).
- Full build v8c from 7017c012 begun on the last two cores: crash fixes and 4 KiB pages (LARP_PC_KNOWN_PAGES). Not driven.
- **12/27 21:12, the owner's picture of V8 direct (v8b), 4K panel, 1920x1088 to 3840x2160, XeSS 2x, middle of the city in rain:** 28 real fps at that moment (33 ms, level, but for three single peaks), longest of the minute 69.4 ms, 1% low 16, 0.1% low 14; card 94%, busiest thread 69%, 11.1 MB copied a frame, card memory 13.1 of 13.9 GB, RAM 8.3 GB. "Really good, better than the latest play session today" (that was v7tq, translated, same panel). Resolution was 4K, not 1440p as I had taken it. To look at: the single peaks up to 69 ms; the pink bar of the counters' title sticks out to the right.

## 2026-12-27 20:42-22:35 - The owner's session on V8 (v8b, direct drawing, 4K panel)
- 1 h 53 min, ended cleanly: no error, no lost card. The longest session with direct drawing so far. Card 149-160 W, CPU 97-130 W, about 14 GB of card memory.
- What they saw: coloured block noise on the sea floor; lines on distant trees and buildings. (The bar at the top is the game's own life bar, no fault.)

## 2026-12-27 23:55 - The noise on the sea floor: found and cured (V8, `f3ef4595`, switch `LARP_PC_TARGETS_BACK=0` for the old way)
- **How the game makes this ground:** it is not streamed. It paints pages into three pictures of 1320x1320 (pixel program 7684dd778f02c82f), packs them with a compute program (542cf11d9113c8ad) into one small texture of 330x330, one texel a block, and copies from there into three packed textures of 5808x5808.
- **Cause:** between the painting and the packing the game says nothing (7,317 "first use" notes, not one barrier target -> read). Our direct drawing trusted the game to say it, so the packer read pictures still laid out as targets and still being drawn. The older renderer finds such things by itself: clean there.
- **Cure:** what was drawn into goes back before every dispatch. Same route, same exe, one switch: with it clean ground, without it noise and squares of a wrong ground. 44-47 real fps in both (one flight each, 4K output, quick build: no speed claim).
- Tests: `draws_of_every_kind` now has the case (fails with the switch at 0); `what_was_copied_out_is_written_anew_only_behind_the_copy` is new and passes with the light waits.
- **Wrong turns, so nobody takes them again:** shaders in a careful form (ground, packer), joined draws, sorting, known pages, missing non-uniform marks, the files and their unpacking, card memory, a missing wait behind copies (42035622, taken back). `LARP_PC_HOME_READS=0` makes it much worse. `LARP_PC_WAIT_PROGRAMS=0` hides it.
- New tools: `LARP_PC_FILES_DUMP=<folder>` (what comes for odd textures; logs copies into them and the game's barriers for the ground's pictures), `LARP_PC_RENDER_LOOK=<hash>` lists the textures a program picks by number, `look.sh` (one flight, one listed frame), route `dive-spot`.

### 2026-12-28 00:24 local: session fixes1, 7 laps in one start, the first to warm up, not in the averages (written by session.py), setting v8f1, run 20261228T031715Z-cba1a8c7: the two picture fixes of 12/27-28 (targets back, writes laid): do they cost anything
| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | both | 34.5 | 28.5 | 25.6 | 39.0 | 0 | 383 | 27.9 | 29.2 |  |
| 2 | both | 33.7 | 23.2 | 16.0 | 62.6 | 2 | 399 | 27.8 | 29.8 | asleep until the card was so far 83, buffers 16, handing the picture over 16 |
| 3 | none | 32.1 | 21.4 | 15.2 | 65.8 | 5 | 401 | 27.6 | 31.1 | asleep until the card was so far 161, waiting for textures 32, buffers 18 |
| 4 | none | 27.5 | 21.4 | 18.3 | 54.6 | 6 | 408 | 26.6 | 36.4 | buffers 25, making textures 9, handing the picture over 2 |
| 5 | both | 27.6 | 25.5 | 18.4 | 54.3 | 1 | 402 | 26.9 | 36.3 |  |
| 6 | both | 27.6 | 26.6 | 25.2 | 39.7 | 0 | 391 | 26.6 | 36.2 |  |
| 7 | none | 32.1 | 25.9 | 16.4 | 61.2 | 1 | 387 | 27.1 | 31.1 | handing the picture over 36, waiting for textures 10, making textures 5 |
- **both** (LARP_PC_TARGETS_BACK=1, LARP_PC_WRITES_LAID=1; 3 laps): fps 29.61, 1% 25.1, 0.1% 19.8, longest 52.2 (worst 62.6), >50 3, CPU 397 ms, card 27.07 + 7.02 ms
- **none** (LARP_PC_TARGETS_BACK=0, LARP_PC_WRITES_LAID=0; 3 laps): fps 30.56, 1% 22.9, 0.1% 16.6, longest 60.5 (worst 65.8), >50 12, CPU 399 ms, card 27.11 + 5.76 ms

## 2026-12-28 01:05 - The striped shadows on walls, trees and buildings: found and cured (direct drawing)
- **Where:** the owner's picture, right at the start of `fast-drive-day`: the shadow of a crane on a wall, cut into rows. Shows in motion; standing still the rows blur together. New routes: `crane-wall` (slow), `crane-rush` (22 m/s to and fro).
- **What the frame showed:** the picture of the traced sun shadow had every second row of tiles black: no rays there at all. All that goes into it (depth, normals, motion) was whole. In the tile list that the rays go by, 9,658 entries, all of even rows, none of an odd one.
- **Cause:** two layouts of that list in one pack. Its writer, `b8f3f7979d6bbc50` (written by hand, byte for byte the one in `shader-replace`), has the wide one: x 9 bits, y from bit 9 (Vodka's `d43fc841`, for 5120 wide). 14 readers in `v7k.pack` still had the old one: x 8 bits, y from bit 8. They read 2y: only even rows, and the lower half of the tiles outside the picture. The 14 trace rays, the pack maker cannot make those anew ("follows addresses into the title's memory"), so they stayed as they were when V7 renewed the writer. The translating renderer swaps all of them together and was always right.
- **Cure:** `victory-cache\scripts\widen_tiles.py` changes three instructions in each of the 14 (as d43fc841 did), Microsoft's assembler and validator do the rest; a program without exactly one such place is refused (none was). In `PrivateBuildV8\bin\direct\wide-tiles`, by `LARP_PC_RENDER_SWAP`; in V8's `manual.ps1` from now on (before: `@WORK@/old\manual-v8-before-wide-tiles-20261228.ps1`).
- **After:** no black rows, the lattice of the crane whole on the wall, same spot, same exe (`sheet-rush` / `sheet-wide`).
- **Not the cause:** waits, sorting, joined draws, known pages, the layouts (two real faults cured there on the way: `6ec289bd`), the two sun tile programs' form (`-SunTiles`), and the two ray passes left out for a structure nothing built (the older renderer leaves them out too).
- Vodka Continued's native renderer does not have this: its translator has the old layout everywhere.
- Layouts (`6ec289bd`): 33 programs of the light that rays bring wrote pictures laid out for reading; 0 now. Left: draws that read the depth picture they are bound to (1 to 36 a frame).
- Session fixes1 (both layout fixes on against off, 3 laps each, quick build): 29.6 against 30.6 fps, but single laps went from 27.5 to 33.7 with either: no verdict.
- "a list is open" panics come from listing a frame alone: 0 in 8 runs without.

### 2026-12-28 01:08 local: laps wide2 (written by laps.py): striped shadows cured (14 tile readers in the wide layout, v8fw) against before (v8f1), by day: what it costs
| lap | setting | fps | 1% | 0.1% | longest | >50 | CPU ms | CPU W | load | busiest | GPU W | card works | with gaps | in the long frames (ms, all threads) | run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | v8f1 | 34.4 | 29.1 | 27.5 | 36.4 | 0 | 375 | 93 | 42% | 68% | 168 | 27.5 | 29.3 | making textures 1292, handing lists over 217, buffers 22 | a7d15788 |
| 2 | v8fw | 34.4 | 26.9 | 23.1 | 43.2 | 0 | 386 | 94 | 44% | 70% | 171 | 27.4 | 29.2 | asleep until the card was so far 251, handing lists over 211, making textures 71 | 47018104 |
| 3 | v8f1 | 33.9 | 26.3 | 25.1 | 39.8 | 0 | 398 | 93 | 44% | 69% | 169 | 27.2 | 29.5 | handing lists over 230, making textures 116, asleep until the card was so far 57 | 59092a38 |
| 4 | v8f1 | 34.2 | 28.2 | 23.7 | 42.3 | 0 | 389 | 93 | 43% | 68% | 168 | 27.5 | 29.5 | handing lists over 233, making textures 159, making what is drawn into 54 | a2be5dcc |
| 5 | v8fw | 34.2 | 25.2 | 20.6 | 48.5 | 0 | 388 | 93 | 42% | 69% | 168 | 27.4 | 29.4 | handing lists over 198, asleep until the card was so far 194, handing the picture over 7 | dff8eeaa |
- **v8f1** (3): fps 34.1, 1% 27.9, 0.1% 25.4, longest 39.5 (worst 42.3), CPU 387 ms, card 27.39 + 2.02 ms
- **v8fw** (2): fps 34.3, 1% 26.0, 0.1% 21.9, longest 45.9 (worst 48.5), CPU 387 ms, card 27.39 + 1.89 ms
- **What the shadow cure costs (laps wide2, `fast-drive-day`, 4K output, quick build v8qf, one start a lap):** with it 34.3 fps, 1% 26.0, 0.1% 21.9, CPU 387 ms, card 27.39 ms (2 laps); before 34.1, 27.9, 25.4, 387 ms, 27.39 ms (3 laps). Same average and card time; too few laps for the lows. Lap 3 is void: the flight tool said `script_camera_not_created` and ended it (no panic, card fine). wide1 drove nothing (route given twice); `laps.py` has `--day` now.

## 2026-12-28 01:35 - v8d is the play version; the beta of Vodka Continued merged
- **v8d** (`6ec289bd`, fat LTO, no PGO, 10 min, 6B51E62A): sea floor plain, crane's shadow whole, no panic, one flight each at 4K (`shots-hunt\pd-sea`, `pd-wall`). Default of V8's `manual.ps1` since now; before: `-Exe v8b.exe`.
- **Merged:** Vodka Continued 1.1.4-beta.2 (`next-release`, e3b6b408) on `v8/next-beta` (80eca4a4), two conflicts (present behind + Streamline's present thread; locks). Their fixes for the native renderer brought to ours: hand-over does not block on the thread that maps memory (0fbcbd14), uploads keep their heaps (8ef19e9a), pools of records (570202e6), stream reads (8ae467a1), eviction check (6c56cd1e). There already: cube faces (a501ffaf), far windows (c35e22bc). Still to do by hand: 7fa8d86c, 47c962d1, 6f324f71, 605b7df9, 0c0d7a6b, aad617d6. Shadow bias of 16-bit depth (32eb0f8a): ours keeps such depth in another format, to be looked at.
- Quick build v8ra of it drives the day route with a whole picture. The pool fix is in both renderers of our one exe: the direct one's goes in first, the older one says "unexpected code" and stays out. To be tidied: it should not try when the direct one runs.
- The official 1.1.3 exe has all its shaders ready here (queue empty in 11 s, 0 misses): it can be measured.

### 2026-12-28 01:42 local: laps official1 (written by laps.py): OFFICIAL Vodka Continued 1.1.3 release exe, its own settings (vo4) against V8 as played, full build v8d, direct drawing (v8pd): 4K output, by day
| lap | setting | fps | 1% | 0.1% | longest | >50 | CPU ms | CPU W | load | busiest | GPU W | card works | with gaps | in the long frames (ms, all threads) | run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | vo4 | 22.4 | 13.6 | 11.5 | 86.9 | 122 | 601 | 92 | 44% | 68% | 148 | 0.0 | 0.0 |  | 9784abf1 |
| 2 | v8pd | 34.3 | 28.3 | 26.6 | 37.6 | 0 | 362 | 92 | 41% | 68% | 169 | 27.5 | 29.4 | handing lists over 218, making textures 43, asleep until the card was so far 19 | 3d41a4ab |
| 3 | v8pd | 34.4 | 29.0 | 25.9 | 38.6 | 0 | 362 | 92 | 41% | 69% | 170 | 27.5 | 29.2 | asleep until the card was so far 37, buffers 7, pages 1 | 7183185b |
| 4 | vo4 | 22.6 | 12.7 | 8.5 | 117.0 | 101 | 580 | 90 | 42% | 66% | 148 | 0.0 | 0.0 |  | da85ddc8 |
| 5 | vo4 | 22.6 | 13.5 | 12.6 | 79.4 | 103 | 593 | 90 | 43% | 65% | 156 | 0.0 | 0.0 |  | 46913241 |
| 6 | v8pd | 34.4 | 29.5 | 25.8 | 38.7 | 0 | 371 | 93 | 42% | 70% | 169 | 27.6 | 29.3 | handing lists over 221, asleep until the card was so far 8, buffers 6 | c22cab9f |
- **vo4** (3): fps 22.5, 1% 13.3, 0.1% 10.9, longest 94.5 (worst 117.0), CPU 591 ms, card 0.00 + 0.00 ms
- **v8pd** (3): fps 34.4, 1% 28.9, 0.1% 26.1, longest 38.3 (worst 38.7), CPU 365 ms, card 27.54 + 1.78 ms
- **OFFICIAL 1.1.3 release exe against V8 (laps official1, `fast-drive-day`, 1920x1088 to 3840x2160, XeSS 2x in both, 3 starts a side, alternating, warm caches, turbo and power as always in tests):**
  | | real fps | 1% low | 0.1% low | longest | over 50 ms | CPU ms a frame | CPU W | GPU W | RAM (panel) |
  |---|---|---|---|---|---|---|---|---|---|
  | official 1.1.3 | 22.5 | 13.3 | 10.9 | 94.5 (117.0) | 326 | 591 | 91 | 151 | 13.9 GB |
  | V8, v8d, direct | 34.4 | 28.9 | 26.1 | 38.3 (38.7) | 0 | 365 | 92 | 169 | 8.6 GB |
  +53% average, 1% low times 2.2. Pictures of both by day looked at (`shots-hunt\vo-day`, `pd-day`): the same scene, shadows and trees. The official one draws with the translating renderer: its native one refuses RX 6000. Not compared: our translating renderer (v8d `-Translated`), other cards.
- Crash cures of the engine's own for BOTH renderers (`engine::crashes`): the emptied request, the freed shader, and new the list of loading work that went on past the end of a thread's stack after a teleport (6f324f71). The older renderer had none of them.
- The merged pool fix lays out 64 MiB for materials' constants; ours had cut that to 32. Two crashes in play on 12/27 came with direct drawing; whether that was why is not known.
- Correction to the pool note above: the 14 MiB more for materials' constants are Vodka Continued's own figure (f9695ffb), 9 of 32 MiB were in use at the most. Not a likely cause of the crashes in play.
- Tests of the merged tree (one at a time on the card): two old failures left (`quad_mask` source, white 519 of 520 on a bright screen); `hooks_tests` 411 mended (it had the figure from before), the new heap test needs 70 textures for our 32 MiB heaps.

### 2026-12-28 02:08 local: laps beta2 (written by laps.py): Vodka Continued 1.1.4-beta.2 merged, their native fixes and the crash cures (v8ra = v8rb, e5371306) against before (v8fw = v8qf), quick builds, by day; v8rt: the same with the translating renderer
| lap | setting | fps | 1% | 0.1% | longest | >50 | CPU ms | CPU W | load | busiest | GPU W | card works | with gaps | in the long frames (ms, all threads) | run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | v8fw | 34.1 | 26.7 | 24.6 | 40.6 | 0 | 387 | 94 | 43% | 69% | 170 | 27.6 | 29.8 | asleep until the card was so far 40, buffers 26, making textures 23 | f9fbc4c4 |
| 2 | v8ra | 32.9 | 27.1 | 19.7 | 50.8 | 1 | 386 | 92 | 42% | 68% | 164 | 29.2 | 30.8 | asleep until the card was so far 9, buffers 5, making textures 1 | b62ea38d |
| 3 | v8ra | 32.8 | 25.9 | 23.6 | 42.3 | 0 | 387 | 92 | 43% | 69% | 164 | 29.0 | 30.7 | asleep until the card was so far 204, handing lists over 199, making textures 17 | 8e8aafaf |
| 4 | v8fw | 34.2 | 26.7 | 25.0 | 40.0 | 0 | 388 | 94 | 43% | 69% | 170 | 27.5 | 29.4 | making textures 905, handing lists over 226, asleep until the card was so far 63 | 45bda8cc |
| 5 | v8fw | 34.2 | 28.3 | 22.9 | 43.6 | 0 | 395 | 94 | 44% | 69% | 168 | 27.5 | 29.3 | asleep until the card was so far 244, handing lists over 222, making textures 98 | ee186e89 |
| 6 | v8ra | 32.9 | 27.9 | 25.9 | 38.6 | 0 | 378 | 92 | 40% | 65% | 164 | 29.1 | 30.8 | making textures 952, buffers 7, handing the picture over 4 | 905df775 |
| 7 | v8rt | 32.7 | 26.5 | 21.0 | 47.6 | 0 | 510 | 98 | 53% | 73% | 162 | 0.0 | 0.0 |  | 3be69abf |
- **v8fw** (3): fps 34.2, 1% 27.2, 0.1% 24.2, longest 41.4 (worst 43.6), CPU 390 ms, card 27.54 + 1.97 ms
- **v8ra** (3): fps 32.9, 1% 26.9, 0.1% 23.1, longest 43.9 (worst 50.8), CPU 384 ms, card 29.09 + 1.69 ms
- **v8rt** (1): fps 32.7, 1% 26.5, 0.1% 21.0, longest 47.6 (worst 47.6), CPU 510 ms, card 0.00 + 0.00 ms

### 2026-12-28 02:17 local: laps steps (written by laps.py): where the merge costs the card 1.5 ms: merge alone (m0), + mapping behind (m1), + uploads' heaps and pools (m2)
| lap | setting | fps | 1% | 0.1% | longest | >50 | CPU ms | CPU W | load | busiest | GPU W | card works | with gaps | in the long frames (ms, all threads) | run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | v8m0 | 34.3 | 28.3 | 26.6 | 37.6 | 0 | 383 | 93 | 42% | 71% | 170 | 27.7 | 29.7 | handing lists over 247, asleep until the card was so far 230, buffers 8 | 08b6d5a8 |
| 2 | v8m1 | 34.2 | 27.4 | 24.7 | 40.4 | 0 | 400 | 94 | 43% | 70% | 169 | 27.6 | 29.6 | handing lists over 211, asleep until the card was so far 209, buffers 2 | 17de812b |
| 3 | v8m2 | 32.9 | 27.3 | 23.2 | 43.2 | 0 | 391 | 93 | 42% | 68% | 164 | 29.2 | 30.8 | asleep until the card was so far 228, handing lists over 226, making textures 22 | 8ae4e041 |
- **v8m0** (1): fps 34.3, 1% 28.3, 0.1% 26.6, longest 37.6 (worst 37.6), CPU 383 ms, card 27.70 + 2.03 ms
- **v8m1** (1): fps 34.2, 1% 27.4, 0.1% 24.7, longest 40.4 (worst 40.4), CPU 400 ms, card 27.63 + 1.95 ms
- **v8m2** (1): fps 32.9, 1% 27.3, 0.1% 23.2, longest 43.2 (worst 43.2), CPU 391 ms, card 29.16 + 1.65 ms

### 2026-12-28 02:24 local: laps steps2 (written by laps.py): the frames' data on the card again with the larger pools (m3 = merge, fixes, cures, 2 MiB steps)
| lap | setting | fps | 1% | 0.1% | longest | >50 | CPU ms | CPU W | load | busiest | GPU W | card works | with gaps | in the long frames (ms, all threads) | run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | v8m3 | 34.0 | 25.2 | 24.1 | 41.6 | 0 | 395 | 93 | 44% | 68% | 168 | 27.4 | 29.7 | handing lists over 209, asleep until the card was so far 195, buffers 23 | 8a1848d3 |
- **v8m3** (1): fps 34.0, 1% 25.2, 0.1% 24.1, longest 41.6 (worst 41.6), CPU 395 ms, card 27.43 + 2.25 ms

## 2026-12-28 02:30 - The merged beta made every draw slower, and why (`3ee0323c`)
- Laps beta2 (quick, by day, 3 a side): before 34.2 fps, card 27.54 ms; beta merged 32.9 fps, card **29.09 ms**, CPU the same. The older renderer of the same build: 32.7 fps, 1% 26.5, CPU 510 ms (1 lap) against 22.5 for the official exe.
- Where (`passes_ab.py`, new: the card's time per pass of two sets of runs): all that draws. Scene 6.13 to 6.63 ms, see-through 0.45 to 0.56, shadows and depth 6 to 22% more, with as many draws. Rays a little less.
- Steps (one quick build and lap each, the difference is 30 times the noise): merge alone 27.70, + mapping behind 27.63, + uploads' heaps and pools **29.16**.
- **Cause:** the pool fix (570202e6) makes the block of the frames' data larger by 32 MiB + 64 KiB. Its first part is to be memory of the card with ordinary memory right behind it in the processor's addresses. For a first part of 124 MiB + 64 KiB no such pair was found in 3 GiB of tries, so ALL of it went to ordinary memory ("0 MiB of the card's and 228 MiB of ordinary memory"), and every draw read its constants over the bus. Nothing said so.
- **Cure:** it grows by whole 2 MiB (61 to 99 MiB), and the log warns when no pair is found. Card 27.4 ms, 34.0 fps (1 lap), "126 MiB of the card's and 104 MiB of ordinary". Card test `two_kinds_of_memory_lie_in_a_row`: 88, 124, 126 MiB always, 124 MiB + 64 or 128 KiB never, + 256 KiB yes.
- Vodka Continued's 1.1.4-beta.2 has the same code: branch `pr/native-frame-memory-row` (on `next-release`).

## 2026-12-28 03:20 - Every open pull request of Vodka Continued held against V8 (`pr_have.py`), and what was missing taken in (branch `v8/next-beta`; built, NOT driven yet)
- `victory-cache\scripts\pr_have.py`: of each open pull request, how many of its code lines V8 has. Already in: 440/444/465/520/523/589/627/634/638/640/642/644/645/646/656/657 (some in a form of our own).
- Taken in: 704 to 708 (engine repairs, for BOTH renderers: vehicle detail points, save and photo deadlines, countdowns, calls into ended objects after camera cuts, the give-back ring); 717, 718, 680, 715, 721, 722, 723, 727, 728, 729 (older renderer, loader, storage); 630 in a shorter form.
- **630, late pipelines:** this PC's own list has 28 the game first asked for during play. `kin.rs` foretells 21 of them (4,745 more to compile, once, at the next start). The rest is made within 15 ms of being created instead of at the first draw.
- Left out, with the reason: 711 (our `LARP_STENCIL_SAME` does it, no gain measured); 511 (`pso_bias.py`: all 1,132 pipelines of that depth format have no offset, so it changes nothing); 710 (off by default). Not looked at closely yet: 429 (memory order for 8 GB cards), 434, 526, 542.
- Tests: larp 391, larp-game 110, larp-gpu 3,192, larp-hle 1,003, larp-loader 98: none failed. Direct renderer: kin, ahead, met, prepare 16, none failed.
- Copies of the frame's data (from the log of `8a1848d3`): 17 to 18.6 MiB a frame looked at, 4.6 to 5.9 sent (1.7 of them because the card may write there), 3.1 to 3.7 ms of threads a frame. On the card plain copies take 0.5 ms, structures for rays 3.2 ms, our own lists 2.0 ms.

## 2026-12-28 03:15 - Three suspects for the card's time looked at again off the game, none worth more work; full build v8f
- **The check of the frame's data** (3.1 to 3.7 ms of threads): AES marks, four pages at a time, bound by memory already. 0.8% of the frame's 380 ms of processor time. Closed.
- **The structures for rays** (3.2 ms by the clock): built on the queue beside; the graphics queue waits 0.07 ms a frame for them. Making them shorter would hardly show. Closed.
- **The gap of 1.6 to 2.2 ms behind the card's work**: more than half of it is our own present list without time marks (measured 12/27, moving it gained nothing). Real waiting is about 0.4 ms. Closed.
- What is left for frame time at 4K is the drawing itself: scene pass 6.1 ms, our own lists 2.0 ms (upscaler and pictures for frame generation), then single programs.
- Taken in: 429 in short (textures of the files leave a full card first, targets last; `f49b8ecd`; for cards with 8 GB, no effect expected on 16). Left out: 434 (we never split that job in direct drawing), 542 (pack maker only), 526 (other way of reading files; helps with damaged disk blocks only).
- Full build **v8f** of `f49b8ecd` (everything up to here). NOT driven. v8e is superseded by it.

## 2026-12-28 03:30 - No V7 fix is missing in V8 (`lost8.py`, line by line)
- V7's tips (`v7/stack` 01433074, `v7/092` 878a1ca1, `v7/direct` 92425117, `v7/shadowtest`) are all ancestors of `v8/next-beta`: 0 commits missing. Of 47,174 lines of V7's own 99.3% are there.
- The other 332, those of the older renderer read one by one: tests, rewritten lines, and places where Vodka Continued has the same or better and theirs stayed (landing sent work, ranks of sparse heaps, resting pages, memory order). No fix lost.
- Between v8d (6ec289bd) and v8/next-beta 32 lines went, each of them rewritten on purpose.

## 2026-12-28 03:25 - Vodka Continued's native engine parts read; one test run prepared
- `batches`, `halves`, `latency`, `order`, `threads`: V8 has its own of each in the main program, for both renderers (job pool, lighting split, longest job first, more recording threads). Nothing to take.
- The log line "records of draws is left as it is" since the beta merge is harmless: their `poolfix` makes the same pool as large (20,000 to 40,000). "element pool: guard installation failed" was in the intermediate build v8m2 only (put in twice); from a57d39ce on it is in place once.
- `victory-cache\scripts\v8f_check.sh` runs all that waits for a free PC, about 35 minutes: v8f's first start over the sea, the wall, v8f against v8d three laps a side, the older renderer three laps, one traced drive at 854x480 (row v8p4). It stops if a start fails. NOT run yet.

## 2026-12-28 03:30 - Vodka Continued's own native renderer built four times, for the two small PRs (`v8native_build.sh`)
- In `PrivateBuildV8\cache\native-exe`: n-main (599c8d52) and n-ground (b15c9be0) for the sea floor; n-next (e3b6b408) and n-row (9c8edd55) for the frames' memory. All four compile. Quick builds (no LTO).
- NOT started. Open: the pack their renderer wants for this card, how it is started without their launcher, and that it is closed on Radeon by them. Before a flight: first start alone, 30 s apart, watched for a lost card.

## 2026-12-28 05:00 - The big PR: branch, loop, guides and text are ready to be looked at (nothing posted)
- **Branch** `pr/one-rx6800-113` (worktree `PrivateBuildV8\prs\big`, 52936504): v8d's code (6ec289bd) on the official 1.1.3 + their newest README; 35 commits rewritten to the noreply address; only two test files differ from v8d in code. 263 commits, about 6 MB to push.
- **New in it:** `scripts/improve` (loop.py: setup, check, noise, improve, ab, laps, route, report; game_cpu.py with the game's RAM; sensors.ps1; shots.ps1; candidates.json; 12 tests), `scripts/improve/direct` (make_pack.py: base by Hustler AMD's maker, ours over it, the 14 readers cured, joined draws), `docs/improvement-loop` (README, AGENT-GUIDE, FLAGS, DIRECT-RENDERER, FINDINGS, MAP with credits), lines in AGENTS.md.
- **Checked without the game:** the loop reads the six official1 laps to the same digit; whole loop run on recorded drives; cure and joined draws byte for byte v7k's; setup and check; sensors. Builds in 201 s (quick).
- **Tests:** all unit tests pass; their v0.7.2 cache guard fails 3 of 4, rightly (the translator changed): said in the PR. hustler-pc one by one 475 of 476 (quad_mask.dxil wants the author's dxc).
- **A pack made anew** (`scratchpad\pack`, 12 min): 27,841 programs, all 27,834 of v7k and 7 more; 8,596 with other code (newer translator). Not seen in the game.
- **To fly before posting, PC free, about 45 min:** loop.py itself (noise), the new pack with pictures against v7k, 3 laps of v8d -Translated on the day route.
- Text: `runners\PR-BIG.md`; steps: `runners\PR-BIG-POSTING.md`.

### 2026-12-28 11:25 local: laps prlaps (written by laps.py): for the big PR: the pack made anew (v8pn) against v7k (v8pd), both v8d direct, and the older renderer of the same build v8d (v8td); 4K by day
| lap | setting | fps | 1% | 0.1% | longest | >50 | CPU ms | CPU W | load | busiest | GPU W | card works | with gaps | in the long frames (ms, all threads) | run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | v8pn | 34.2 | 28.3 | 24.8 | 40.3 | 0 | 363 | 90 | 41% | 69% | 167 | 27.6 | 29.4 | making textures 1448, handing lists over 219, asleep until the card was so far 21 | 78a43265 |
| 2 | v8pd | 34.4 | 29.1 | 28.0 | 35.7 | 0 | 360 | 91 | 40% | 68% | 167 | 27.8 | 29.5 | handing lists over 227, asleep until the card was so far 214, handing the picture over 6 | f632c348 |
| 3 | v8pd | 34.4 | 28.7 | 25.4 | 39.4 | 0 | 369 | 93 | 42% | 68% | 168 | 27.9 | 29.6 | asleep until the card was so far 7, buffers 4, pages 0 | 3dfb8bfb |
| 4 | v8pn | 34.5 | 28.6 | 21.3 | 47.0 | 0 | 357 | 91 | 40% | 70% | 168 | 27.5 | 29.2 | handing lists over 212, asleep until the card was so far 197, waiting for textures 31 | 16f0c0df |
| 5 | v8pn | 34.2 | 27.1 | 24.6 | 40.7 | 0 | 368 | 92 | 42% | 68% | 168 | 27.6 | 29.5 | making what is drawn into 434, asleep until the card was so far 29, buffers 18 | f2b044a7 |
| 6 | v8pd | 34.5 | 29.4 | 27.9 | 35.9 | 0 | 365 | 92 | 41% | 70% | 167 | 27.5 | 29.3 | handing lists over 221, buffers 12, asleep until the card was so far 10 | ddc549c7 |
| 7 | v8td | 32.5 | 27.2 | 25.2 | 39.6 | 0 | 477 | 96 | 51% | 74% | 157 | 0.0 | 0.0 |  | 4a40c8e4 |
| 8 | v8td | 32.6 | 27.2 | 25.7 | 38.9 | 0 | 466 | 96 | 49% | 72% | 160 | 0.0 | 0.0 |  | e2c2c263 |
| 9 | v8td | 32.8 | 25.1 | 12.5 | 80.0 | 1 | 463 | 95 | 49% | 71% | 161 | 0.0 | 0.0 |  | 40379fee |
- **v8pn** (3): fps 34.3, 1% 28.0, 0.1% 23.6, longest 42.6 (worst 47.0), CPU 363 ms, card 27.54 + 1.83 ms
- **v8pd** (3): fps 34.4, 1% 29.1, 0.1% 27.1, longest 37.0 (worst 39.4), CPU 365 ms, card 27.75 + 1.71 ms
- **v8td** (3): fps 32.6, 1% 26.5, 0.1% 21.2, longest 52.8 (worst 80.0), CPU 468 ms, card 0.00 + 0.00 ms

## 2026-12-28 11:50 - Big PR flown in the game; the loop rewritten in PowerShell (commit 56aa81d5, local)
- **The loop as written last night did not work in the game.** Found by flying it: no runtime folders beside the program, no `settings.xml` (VIrage refuses to start), settings in a folder without the title's number (the game ran with its DEFAULTS), no FSR path, no panel, no fixed clock, frame generation off, VIrage's DLL left after a cut-off start, waiting for typed input. Cause: written new instead of from our working scripts, and tested on recorded drives only. All carried over now, each with a check.
- Now Windows PowerShell 5.1 (the owner: every PC has it; Python has to be installed). `scripts\improve\loop.ps1`, `test-loop.ps1` (29 checks). Python version kept in `@WORK@/old\loop-py-20261228`. The shader file tools (`direct\*.py`) are still Python.
- **Same numbers as our own tool:** lap-day, 4K, FSR performance, XeSS 2x, v7k: 34.3 fps, 1% 29.2, CPU 386 ms, 93 W, card 28.0 ms, 169 W. `LARP_PC_SORT=0`: 33.7 (-0.6; known: 0.55). Equal starts: 1.7 fps apart with free clock, 1.0 with fixed clock (1440p, the game's own upscaler).
- Killed mid-start: game, VIrage and sensors gone, turbo back, second copy refused (exit 3).
- **Pack made anew** (render.pack of 04:18): 34.3 fps against 34.4 of v7k (3 laps each), same picture side by side by day, crane's shadow whole. Compile once 12 min (our tool's 15-minute limit cut the first start off).
- **Older renderer of v8d at 4K, XeSS 2x, by day (v8td, 3 laps): 32.6 fps, 1% 26.5, CPU 468 ms, 96 W, card 159 W; the official 1.1.3 has 22.5, 13.3, 591 ms.** RAM by the log 11.7 against 16.2 GB.
- `docs\improvement-loop\SWITCHES.md`: 153 switches tested so far, defaults checked in the code, verdicts. `LARP_SEND_AS_PREPARED_PARTS=6` in manual.ps1 counts as 4 (the code's cap). `LARP_DEFER_LISTS=0` is the first thing for 16 threads and fewer (5700G + RTX 3060: 20 to 25% slower with our default, 12/07).
- Trap: a start cut off by VIrage's time limit leaves the test program under `larp-134-v6.exe`, and the next run saves THAT as the one to put back. Cure used: copy `larp-134-pgo.exe` over `larp-134-v6.exe.before-virage`.

## 2026-12-28 12:20 - The loop got clocks, queues, busiest threads and a wait trace of its own (local commit)
- `scripts\improve\native.cs`, `trace.ps1`, `loop.ps1 trace`: the method of `chain_map.py`, events from Windows straight into memory, no xperf. Test program with known waits (4 ms, 6 ms, 5 ms timer, a bystander): 4.0, 6.0, 5.4, 0. 30 checks pass.
- NOT yet flown in the game: one traced lap with each renderer, about 5 minutes. Then fill `@@TRACE@@` in PR-BIG.md.

## 2026-12-28 13:00 - CORRECTION: V8 uses MORE RAM than the official release, not less
- The panel's figure (13.9 against 8.6 GB) and the working set in the log (15.9 against 11.4) leave out memory in 2 MiB pages: 6 GB by `LARP_LARGE_HEAP_MB=6144`, 2.3 GB of the title's heaps. Counted as what the whole PC has in use more than before the start (4K, fast-drive-day, 3 laps each): **official 1.1.3 17.2 GB, usual renderer 20.7, direct 19.6** (good to about 0.5; for the direct one the use before the start is taken from the official laps between them). 1440p: official 16.2, v8b 20.4.
- **V8 without our settings added 28.4 and 28.8 GB** (cw, v8p): `budget_mb` of the unpacked-file store was 12,288 MB from 48 GB of RAM on (dfd9b313); 1.1.3 has 768. Now 2,048, as in play. Below 48 GB nothing differs from 1.1.3. The owner remembered it: 2 GB in place of 12 was our cure for the page-moving bursts (tn1, 12/25: over 50 ms 7.3 -> 3.0), but it stood only in the play script, never in the code. The direct renderer does not use this store. Not flown: 2 GB without the SSD store.
- The loop counts RAM this way now (`Counters.RamUsed`, against the moment before the start). Older notes in this file that speak of saved RAM go by the panel or the working set and are wrong in the same way.

## 2026-12-28 13:30 - Looking for more traps like the 12 GB store; the 6 GB block and direct drawing
- 21 switches that 1.1.3 has too, defaults compared in the code (by the lines around each switch; for 3 of them nothing was found to compare): only two differ, `LARP_SUBMIT_AHEAD` (on) and the cap of `LARP_SEND_AS_PREPARED_PARTS` (4, was 3), and we fly with both. Amounts that go by the PC's RAM: only the unpacked-file store (cured) and the compile workers (from PR 2089, held back by free RAM). No second trap found.
- **All 227 direct drives had `LARP_LARGE_HEAP_MB=6144`; it was tested on 12/25 with the older renderer only.** Whether direct drawing uses it is not known.
- `victory-cache\scripts\block_used.ps1`: how much of the block a running game ever wrote (proven: 300 of 1,536 MB). `PrivateBuildV8\cache\loop-fly\ram-flights.ps1` flies all of it, about 30 minutes, no new exe: trace and block, direct with and without the block, older renderer without switches at 2 against 12 GB. NOT started.

## 2026-12-28 12:50 - RAM flights: direct drawing needs 1 GB of the 6 GB block; the loop's trace flown in the game
- 4K, FSR performance, XeSS 2x, lap-day, 2.30 GHz, by `loop.ps1` (RAM = what the whole PC has in use more than before the start). `block_used.ps1`: 685 of 6,144 MB ever written (title heaps: 892 of 1,172 and 277 of 1,536).
  | direct drawing | laps | fps | 1% | CPU ms | RAM GB |
  |---|---|---|---|---|---|
  | 6 GB block (t10; t13) | 3; 2 | 34.4; 34.4 | 28.0; 24.3 | 379; 382 | 19.8; 19.9 |
  | none (t10) | 2 | 34.3 | 28.2 | 384 | 14.5 |
  | 1 GB (t13) | 2 | 34.5 | 28.7 | 372 | 15.0 |
  One lap with 6 GB had a single frame of 232 ms (handing lists over 213); cause not looked at. One start without the block: `script_camera_not_created` (VIrage's known error).
- **`PrivateBuildV8\bin\manual.ps1`: `LARP_LARGE_HEAP_MB=1024` for direct drawing** (6144 stays with -Translated). Before: `@WORK@/old\manual-v8-20261228-before-1gb-block.ps1`. Not played yet.
- Older renderer without any switches, 1440p by day (t11, 2 laps each): unpacked files 2 GB: 35.5 fps, 1% 17.5, 520 ms, 20.4 GB; 12 GB: 35.5, 18.1, 526 ms, 26.2 GB. Still about 4 GB over 1.1.3 with nothing set: to look at (upload store 1 GB, lingering, title heaps taken whole).
- Trace in the game (trace9, trace12): 30.0 ms a frame, 22.0 of it asleep in `pc-landed` until the card is done, threads one after the other 5.8. Faults found and cured: generated pictures counted as frames, presenter not found, no names without the .pdb. Local commit in `prs\big`.

## 2026-12-28 14:00 - Call paths in the loop's trace; the wait chain guide; the power window in the texts
- The owner: leaving the call stacks out for testers "is basically sabotage", it is how the best work on the wait chain was done. Right. `native.cs` records the whole path of each sample and of each thread that comes back on a core (Profile + CSwitch stacks, as our xperf traces), in memory, one packed file. `trace -Read <file> -Frame 1 | -Function x | -Thread x | -Depth 30`.
- Proven on `cache\loop-fly\known\knownpaths.rs`: planted hitch found (frame 35.5 ms: worker 26 ms in `load_texture`, planner asleep in `wait_for_lists`). 33 checks. NOT flown in the game yet: `cache\loop-fly\path-flight.ps1`, about 3 minutes; to look at: events lost, paths through the title's code, file size.
- `docs\improvement-loop\WAIT-CHAIN.md` new. Fixed clock: with turbo (12/24, 13 drives) the clock moved 2.9 to 3.17 GHz within a drive at 131-154 W (one more dropped to 2.2 GHz); fixed 2,300 MHz to the digit at 87-104 W.

## 2026-12-28 13:45 - Call paths flown in the game; LARP_DRIVER_THREADS (video cTEpM9hVsL0 = Tequila 116, 197, 209)
- **trace14** (direct, 4K): no events lost, paths through the title's code readable, 14 MB. Longest frame 40.1 ms: `pc-shows` 20 ms asleep until the card was done and 9 ms in `paced::sleep_until` (the even beat holds the picture): to look at when optimizing.
- **`LARP_DRIVER_THREADS`** is read by `native/` only; `0` = left alone = the default there. Tequila keeps the driver's threads on the last core by default: 47 frames over 50 ms, 0 with `=0`, 33 again. A second cause there: every 5 s a Toolhelp walk over all threads of the PC.
- Here: "D3D Background" threads 0% over whole starts (Radeon, warm cache). Older renderer with `LARP_DRIVER_CORES=2` (16 threads held on 2 processors, seen in the log): 35.8 against 35.7 fps, over 50 ms 21 against 17 (t15, 2 laps each): no difference.
- That walk costs 60 ms on this PC (6,370 threads), the process asked itself 0.05 ms. Ours did it only with `LARP_DRIVER_CORES` and the NVIDIA throttle (both off), in tools and at exit. Now `larp_core::own_threads()`, after mayathaim-hue. Vodka Continued's native renderer: in preparing and in a diagnostic only.
- VIrage walks through all programs inside the game once a second, 27 ms on its own thread: frames with it 31.7 against 31.3 ms on average; not behind the long ones.
- **Vodka Continued PR 779 is our `pr/native-frame-memory-row` (9c8edd55), same cause and cure: do NOT post ours.** Taken out of PR-BIG.md. `pr/native-ground-pages` stays. PR 766: 24 programs for RX 9000 from Tequila, to look at for RDNA 2 later.
- The owner on 12/28 13:15: no asking for the PC today, they say when they play.
- Flown after it (13:45): new build with `own_threads` and the 2 GB default: direct 34.5 against 34.4 fps, 380 against 389 ms (t16, 2 laps each). Trace18, older renderer, nothing set, 1440p: 32.6 fps traced, 20.7 GB; 23.3 of 30.6 ms a frame are work on the chain, the 8 `larp-list` threads busy 26 ms of it (play uses 12). The loop flies a start again when VIrage cannot place its camera (2 of 45).

## 2026-12-28 - The big PR holds everything for `native/` now (the owner: "1 big PR with everything, I meant it")
- Six fixes in `native/`: 931122e0 (sea floor, was b15c9be0), the ray light laid out for writing (port of f923378b, new test, fails with `LARP_PC_WRITES_LAID=0`), 0d09b364, ad3c0a8c, 426715ad, 7a6374ec (the four `pr/native-*` branches of 12/27). No duplicate upstream on 12/28.
- Card tests of `native/` one after another: 601 of 602 (519 for 520, known on Radeon). Its program builds. NOT run in the game: closed to RX 6000.
- Not brought over: `LARP_PC_HOME_READS` (patches at 4K): `native/` copies into textures in their layout at home, so it needs our layout for copies first; nobody has seen the patches there. Frame memory row: PR 779, and 1.1.3 has no larger pools.
- "Smaller pieces" is gone from PR-BIG.md.
- **Names from 12/28 on:** "usual renderer" (translates), "Vodka Continued's native renderer" (`native/`, mostly RTX), "**Radeon native renderer**" (ours, `LARP_DIRECT=1`; before: "direct renderer", "direct drawing"). Guides and PR text changed, guide file is now `RADEON-NATIVE.md`; the switch keeps its name.

## 2026-12-28 ~15:00 - PC crashed (blue screen 0x124), game not started: processor cache error, most likely the undervolt
- Stop 0x124, status B2200000 001D110A: the same code to the digit as on 12/21 20:16 (that one: bank 19 = L3 slice, "Cache Hierarchy Error"). No WHEA record written this time; the dump needs admin rights (not opened).
- No play start today (no `before-v8-play` folder after 12/27 22:40), no job of ours running. Turbo on.
- ThrottleStop 9.7 (starts with Windows), profile Performance: core -50 mV (0xF9A00600), **cache -32 mV (0xFBE0061E)**. Undervolt first noted 12/20 10:36; no 0x124 in the log of the 60 days before 12/21.
- 12/21 23:54 stop 0x1E may be the same cause (not proven). The memory errors of 12/07 came before the undervolt: another matter.
- Advice given: cache offset to 0 first, core stays. Nothing changed by us. If it is changed: fps/W of before and after are not strictly comparable, fly the best build once more as the new base.
- 12/28 15:27 the owner set core -30.3 and cache -30.3 mV (from ThrottleStop.ini). The cache moved by 2 mV only; advice: cache to 0.
- 12/28 15:31 the owner: cache 0, core back to -50 mV; they test it by playing. A new 0x124 now would point at the core offset or the hardware. New base lap of the best build before the next comparison.

## 2026-12-28 16:45 - RAM that falls in play, and what lies in the shared memory (looked at while the owner played v8d; nothing flown)
**The fall is Windows, not the game.** User's session: 16:25:17 to 16:25:23 the game's own RAM in use 7.8 -> 3.5 GB while what it holds (committed) stayed at 24.6 GB. The same in 4 of 16 earlier play sessions that have these columns, mostly 31 to 34 min in, by 2.0 to 2.5 GB. Afterwards 2.1 GB of "Memory Compression", page file 86 MB, 35 GB available. Nobody trims in our code; who asks Windows for it is not known.
- 10 min later 1.5 GB had come back: about 3 GB were not touched in all that time. Good for PCs with 16 GB.
- What comes back is unpacked page by page, in the frame that needs it: possible long frames, NOT measured. Test: a lap with the working set emptied in the middle, traced; then the same with a hard least working set (`SetProcessWorkingSetSizeEx`), only from 32 GB on.

**Shared memory, lap t16-2-new (1,588 MiB by the game's own count; sensors add the desktop's):** 1,301 MiB = the title's own heaps, one memory for both processors, shown in place (14 blocks; 15,919 of 517,343 buffers lie there); 100 MiB frames' data the processor also reads (has a copy on the card); 64 MiB buffers for rows (at most 256); about 120 MiB driver, XeSS and small ones (by subtraction).
- Not to be moved to the card whole: the processor would read its own heaps over the bus, and the card is at 14.9 of 16 GB.

**What does travel, a frame (last 300 frames of the lap):** frames' data 17.2 MiB (2.9 ms of processor threads; other intervals to 3.7), buffers 11.9 MiB, of that **7.7 MiB buffers the card writes too** (sent whole each time, never compared). About 29 MiB a frame, 1 GB/s.
- **To do, in this order, after the PR:** (1) those 7.7 MiB: which buffers, does the engine really write all of it; (2) the 17.2 MiB; (3) which of the shown blocks the card reads often, those alone to the card; (4) the 4.4 GB of shared memory in the first 40 s of a play start.

## 2026-12-28 17:30 - Fewer copies: branch `work/fewer-copies` (worktree `PrivateBuildV8\prs\copies`, from abe3a285; the PR branch is untouched)
- **CORRECTION to 16:45:** the frames' data is NOT 17 MiB sent a frame. 16 to 18 MiB are looked at, 4.3 to 6.2 sent as new and 1.2 to 2.2 in small pieces (the marks of 12/27 are on). Buffers 11 to 13 sent. Together about 18 to 20 MiB a frame, not 29.
- **Buffers the card may write, 7.4 to 7.7 MiB a frame, sent whole:** census of 12/27 (20261227T063439Z-55222f42) names three: instance descriptions for rays (0x75480: 4.1 MiB in 4 unlocks; written 64 bytes each from the first on, number in ebx), light grid's list of lamps (0xa05ce0, filled by 0x544ad90 which returns the number; 2,160 KiB and another of 240; number 0 through 15 s of the owner's session), list of 164-byte entries (0x384c0, number at +0x18, at most 274 of 6,976 in the session).
- Change: the three calls of the engine's unlock bring the bytes (`hooks::counted`, `buffers::written`); 0 = nothing goes. No comparing, so a counter that is reset to the same value cannot get lost. Expected: 7.5 -> 0.5 MiB a frame, a third or more of all that travels.
- Check in the game: `LARP_PC_KNOWN_CHECK=1` counts pieces behind the ends that are new (must be 0). A/B live: `LARP_PC_COUNTED_LISTS`.
- **Next:** (a) lap with the check, pictures (lamps by night, reflections), then laps on against off; (b) 2.2 to 4.5 MiB a frame of buffers at their making; (c) 1.9 MiB of the frames' data that go because the card may write there. The looking itself (3 ms on a thread) was split over helpers on 12/27 without a gain.

## 2026-12-28 17:20 - The owner's reports while playing: stutters at new scenes, grainy hair
- **Recording 1 (17:10, 60 s, a cutscene): 24 fps exactly (41.7 ms, 95% 42.1), no frame over 50 ms.** 24 pictures a second doubled to 48 do not fit a 60 Hz panel evenly. (A first count said 83 ms once: the marker missed a frame, not the game.)
- **Hair:** FSR 3.1.6 draws 1920x1088 up to 3840x2160 (our own pick for RDNA2: 2.0 ms against 4.8 of 4.1.2 at 4K); it gets colour, depth and motion, while exposure, reactive and see-through come empty from the game's own call. No report of the same look elsewhere (Tequila 178 is stretched hair, another matter). The race of the hair tables (VC 49, usual renderer) is unlikely in ours, not tested.
- **To test:** one scene with a face at 4K: 3.1.6, 4.1.2 (`LARP_FSR_VERSION=4.1`, needs a start), upscaler_mode quality; then a mask for hair made of the game's own material marks.
- `hooks::counted` test passes (work/fewer-copies).
- **Recording 2 (17:17:23, 180 s, play): 48 frames over 50 ms, 31 over 80, 15 over 150**, in bursts at 19 s, 33 to 36, 46 to 51 and 78; the longest 550 ms at 50.7 s, when shared memory grew by 256 MB. Steady parts: 33.3 ms, 95% 34.2. In the four longest the frame waits for the card (462 of 550, 317 of 348, 309 of 344, 200 of 325 ms; `pc-landed`), not for a processor (at most 1 ms).
- At the same time (50.1 to 51.2 s against 62 to 68 s): `Reads::work` 907 against 37 ms a second, unpacking 386 against 16, textures laid out 251 against 11, `Field`/`Stock::make` and copies that a steady frame has none of. What the card itself does in those 0.5 s is NOT known: this recording has only processor threads. Files: `cache\loop-fly\play5.trace`, `play6.ps1`, `play7.ps1`.
- **Next:** the same moment with the card's own times (our clock.rs, `LARP_PC_CARD_CLOCK`-like switch, or a start with the counters), then spread or put off what comes in at once.

## 2026-12-28 17:42 - The save menu draws the world at full power; first start of the fewer-copies build; a character without skin
- **Save menu, end of the owner's session (17:25:34 to 17:26:28, v8d): 3D 85%, 153 W, core about 2,100 MHz; another menu at 16:59: 31%, about 1,100 MHz.** The title has a switch that freezes the phases (0x27e5980: object [0x74f8ab8], owners at +0xc: 4 menu, 8, 0x40; it sets +0x753 of the 19 phases with +0x760 = 1; 27 never freeze). 0xb87a50 takes owner 4 away for a moment and later puts it back only if owner 4 is still there (0xb87ab1): never. That this is what the save menu runs into is NOT proven yet (to read live: `scratchpad\menu.py`).
- **`work/fewer-copies` (61b76767) in the game: 2.2 to 3.0 MB copied a frame against 9.4 to 9.6 with `LARP_PC_COUNTED_LISTS=0`, standing in one street;** behind the ends 25 million pieces looked at, none new. (The check does not see what was written before the first count.)
- **The player's character has no skin (clothes, hair, teeth and shoes are there) when the save of 17:25 is loaded:** with the new build, with the lists off, with v8d (the play build) and with v8d's older renderer. So not the copies, not the PR branch, not one renderer. Starts: `cache\loop-fly\menu_play.ps1`, a copy of the save.
- **CORRECTION (18:00), the character without skin: no fault of ours.** The play folder has the owner's mod Protagonist Swap (`bin\winmm.dll`, guest in Lucia's place), a test folder has not; the save names guest's pieces, so without the mod the body is missing. Test starts with this save need `winmm.dll` and `protagonist-swap.ini` beside the exe.
- **CORRECTION, the save menu: 0xb87a50 has nothing to do with it (its words stay 0).** Read live: the pause menu sets bit 4 (19 of 19 phases frozen, 15 to 30% 3D); "Save Game" and "Load Game" close it (bits 0, 19 drawn) and open a page of their own, an entry of the save queue (ring [0x78ccca0], count 0x78ccd68, before-first 0x78ccd64; kind at +0xc: 0xb save page, 0xc load page by the title's own mask at 0x18f8cd0), which never freezes: 91 to 98% 3D. Cure: `apps/larp/src/title_opt/save_page.rs`, detour of 0x1d79010, bit 2 of the title's own switch 0x27e5980 while such a page is first and under way; `LARP_SAVE_PAGE_STILL=0`. Both renderers, all cards.

## 2026-12-28 18:03 - The save page holds the world (4b679996), FSR 4.1 on the hair, and 1088 rows
- Build 104B48E4 (quick; world frozen 0.01 to 0.02 s after the page opens (kinds 0xb and 0xc both seen), drawn again when it closes, picture right.** 2.3 to 2.5 MB copied a frame. The body is there with the mod. Not tried: saving into a slot, loading from the page, Settings/Store/Help/Photo Studio. Unit tests 2 of 2; the manifest's tests not run yet.
- FSR 4.1.2 against 3.1.6, the same place, two still pictures (another pose): strands apart, less grain, lit tips still crumbly. Card 98 to 99% at 29 to 30 real fps against 88 to 95% with 3.1.6.
- **The owner's idea: 1920x1088 to 3840x2160 is 2.0 across but 1.985 down** (hooks_upscaler `side`, tiles of 16: 67.5 -> 68). Test written, NOT run (card needed, the owner plays): `fidelityfx_tests::thin_wires_by_the_rows_they_are_drawn_with`, 1080, 1088, 1088 to 2176, and 1440 rows, still and moving, 3.1.6 and 4.1.2; run with `HUSTLER_FSR=<bin\fsr>` `HUSTLER_WIRES=3.1` / `4.1`, `--ignored --nocapture`.
- **Next, card free:** 1. the wire test; 2. if 1088 hurts: 1080 rows shown of 1088 drawn (tell the library 1080, check who else reads the size), or 2176 rows out and 8 cut off at top and bottom; 3. the other menu pages, a save and a load from the pages (with a copy); 4. speed laps of the copies; 5. the card's own times at a scene change (stutters, recording 2).
- **18:03: play build is v8g (104B48E4, QUICK build, 4b679996: counted lists + save page) with FSR 4.1, by the owner's wish;** `manual.ps1 -Exe v8d.exe` and `-Fsr 3.1` go back; the script before: `cache\manual-before-v8g-20261228.ps1`. Started for the owner, all four changed places read in the running game. Owed: fat LTO build of it, speed laps against v8d, a save into a slot and a load from the page.
- **Stutters, recording 2 taken further (18:15):** in the 15 frames over 150 ms the threads wait; no single function stands out (reading and unpacking 100 to 500 ms of all threads' time in some, near none in others). The 256 MB of shared memory at the worst one (550 ms at 50.7 s) are our own buffers for rows (16 of 16 MiB, `files_card::CHUNKS`): all in use, a whole scene of textures at once. The card was NOT full (about 15.1 of 16.4 GB, all programs). Textures that become finer are held to 16 MiB a frame, new ones are not, and 64 MiB go in one list (`AT_ONCE`).
- **To try, card free:** the card's own clock at a scene change; then `LARP_PC_FILES_AT_ONCE_MIB=8`, `LARP_PC_COPY_LISTS=1`, and a share a frame for new textures as well.
- Seen in passing (test start 17:56, 6 min in one street): 5,933 textures finer and 5,928 coarser, 102,592 made: the same ones back and forth. Who asks for that is to be found out.

## 2026-12-28 18:30 - RAM of the running game taken apart, spills of the whole pack, Bogdy's new engine (looked at while the owner played v8g; reading only)
- **Queues (user's session, 4 looks): 3D 97%, Compute 0 27%, Compute 1 and 3 nothing.** On Compute 0: structures for rays (18,312 lists in the test of 17:56) and Intel's frame generation; how much of each is not known. Rays themselves are traced on the graphics queue. The game's own async compute is off by our laps of 12/27.
- **RAM (`scripts\memmap.py`, `memempty.py`):** 17.9 GB look as if in RAM, but **4.4 GB of that are the CARD's memory seen through the bus** (a page takes 219 us to read; ordinary ones 9): Windows counts them as the game's. About 13.1 GB are RAM. (So part of the "RAM that falls in play" of 16:45 may be that and not trimming: to be looked at again.)
- **Never written:** shared heap 928 of 1,536 MiB (pieces of 64), a heap of 564 MiB in large pages 548, main heap 164 of 1,172. The heap of 199 MiB is empty too, but takes no RAM.
- **Largest single thing:** streamed pool 2.4 GB, about 1.75 GB of it chunks for the card, which has its own copy. To take it away one has to know that nobody reads it again (first copies, buffers made anew, the processor).
- **Spills: `scripts\spill_all.py`, all 2,682 compute programs of v7k.pack, largest first, running at idle; so far none.** Before only 130 had been looked at. Pixel programs not begun.
- Bogdy: see `BOGDY-PORTS.md`.
- **18:32, the owner meant spills into the card's memory:** two kinds. (1) Registers: `spill_all.py` now takes light and ray programs first; 118 of 2,682 read, none spills; a53a7977 154 registers (was 256 + 96 B), be14e72d 204 (2 waves of 64; hardly ever dispatched). Known from 12/17: 7 small spillers with groups of 1,024 threads. Pixel programs (8,541) after that. (2) Data the card reads from RAM over the bus: 7,436 of 205,362 buffers made were shown in place; the log names them by kind now ("read over the bus", `buffers.rs`, branch `work/bogdy-ports`, not compiled yet).
- Ports 1 to 5 of `BOGDY-PORTS.md` compile (cargo check); unit tests running at idle. Not flown, not committed.

## 2026-12-28 18:40 - Full build v8h; three corrected memory errors; textures somebody waits for
- **`PrivateBuildV8\bin\v8h.exe` DF91B33C** (475a9477: v8g's code and a test; fat LTO, one unit, native, no PGO; 24 min on two cores, beside the owner's game). NOT flown yet, `manual.ps1` still starts v8g. Try: `manual.ps1 -Exe v8h.exe`.
- **Corrected memory errors (WHEA 47): 16:57:06, 18:32:56, 18:33:21**, three addresses (0xff71cbac0, 0xe5ff7cc40, 0xde535cbc0); the last two with the game, the fat LTO and a test build at once. Corrected: no data lost. The PC has had such before (1,733 on 12/07, 666 on 12/16, 554 on 12/11). The test build was stopped; heavy builds wait until the owner has closed the game. The spill count goes on. None new until 18:37.
- `BOGDY-PORTS.md` 7 written (`files_card.rs`): what somebody waits for goes first with what it builds on (`LARP_PC_WAITED_FIRST=0`), lists of 16 MiB and 256 textures (was 64 MiB; `LARP_PC_FILES_AT_ONCE_MIB`), and for a trial `LARP_PC_NEW_MIB=<n>`: a frame's bytes for textures that show nothing yet (off). All live.

## 2026-12-28 19:10 - The owner closed the game (save written 19:06:42 with the save page's fix: saving works; backup `cache\save-after-play-20261228-1906`)
- **Thin wires, 1080 against 1088 rows (off the game, 48 wires, 34 frames; `wires.sh`): the rows do not matter, the version does.** Unevenness along a wire (flat/steep), to 3840x2160: FSR 4.1.2 from 1080 still 10.9/10.0, moving 11.5/16.9; from 1088 10.5/9.8, 12.1/17.4; from 1440 10.7/10.1, 12.3/12.2. FSR 3.1.6 from 1080 31.9/30.0, 20.5/30.1; from 1088 31.1/29.9, 20.5/29.6; from 1440 22.6/21.6, 12.0/12.6. (Drawn wires, not the game's hair.) So 4.1 is what helps hair. 1080 rows are 0.7% fewer pixels, no more.
- **New symptom (user):** now and then the picture is lost for about 500 ms while the UI still moves and the sound goes on. No reset of the driver in Windows' log; the card had 14.9 to 15.1 GB in use at times. The graphics queue waits for the mapping queue before each group of lists (`mapper.before`, submit.rs:421), and that is a copy queue: suspect, not proven. `scripts\flight_recorder.ps1` (queues of the card, a minute in RAM, written when asked) is ready, not used yet.
- "A pipeline that will not draw": mesh programs 828a696875ea03ab, 70d588acad8f62c4, 6c5f1631712c572e (18:40) and pixel 9c8f5e9db97e9230 (17:22) are not in v7k.pack at all: something was not drawn there. To find: which shaders those are.
- Spills: 907 of 2,682 compute programs read, none.

## 2026-12-28 19:22 - THE FREEZES OF 500 ms WERE MY SPILL COUNT; ports in the game; 1080 rows stay
- **Proven, test game standing still at 4K: with `spill_all.py` running (26 threads) a frame of 300 to 520 ms nearly every 5 s; stopped at 22:13:43 UTC, then none over 47 ms.** It had run on 2 threads behind the owner's game from 18:19 to its end at 19:06: their "I lose the image for 500 ms, UI and sound go on". AMD's compiler opens the graphics driver at every start; 32 at once leave the processor at 10%, so they stand in a line there. `spill_all.py` refuses to start now while a game is open. (The stutters of 17:20 came before it: still open.) So the copy queue is NOT shown to be at fault.
- **Build E2877DD1** (8bec2ebd, quick; before it AC55835D with the same code but for `LARP_PC_HEAP_AHEAD`): five commits on `work/bogdy-ports`. In the game: picture right, bottom edge clean at 1080 rows; **the owner: "the 1080 really helped on screen definition": 1080 stays** (the wire test had shown no difference; it does not measure sharpness).
- Ray structures, careful against as before, live, standing: 34.15 against 33.97 ms (2 and 3 lines of 5 s): nothing to see. Stays on.
- Shared heap in pieces of 16 MiB: 1,392 MiB in place of 1,536: 69 pieces made ahead fill the gaps again, 24 waited for; 10 blocks lie in two pieces (2 before): watch. `LARP_PC_HEAP_AHEAD=0` is in the laps now.
- Copied a frame (1,800 frames): 2.35 MiB: new 0.85, buffers the card writes 0.55 (of that the counted lists 0.34, were 7.5), where the card wrote 0.54, at the making 0.17. 70 MB a second: nothing more to win there.
- Read over the bus, standing: 170 buffers, 17 MiB in all (62 of bind 0x1 7.1 MiB, 12 of bind 0x8 3.9).
- Spills: 1,421 of 2,682 read, all light and ray programs among them: four small ones, eeed82b8 (hits on skinned models) 224 B, 6832a9da and 6b82bc7d (CollectTriangles) 48 and 32, 1d434307 (decal trails) 16. The rest when no game is open.
- Tests: all pass, the card test `the_card_has_what_the_processor_wrote...` with the counted lists too.
- Laps `laps1` (g = v8g quick, n = new quick, z = n with `LARP_PC_HEAP_AHEAD=0`; 2 each, FSR 4.1) running since 19:21.

## 2026-12-28 19:35 - `laps1`: v8g against the new branch, FSR 4.1, 4K from 1080, lap-day, 2.30 GHz (2 laps each, quick builds)
| | fps | 1% low | frames over 50 ms | CPU ms a frame | CPU W / GPU W | RAM GB |
|---|---|---|---|---|---|---|
| g: v8g's code, quick | 31.5 | 23.8 | 3.0 | 403 | | 19.8 |
| n: E2877DD1 | 31.2 | 24.0 | 0.5 | 428 | 105 / 178 | 20.4 |
| z: the same, `LARP_PC_HEAP_AHEAD=0` | 31.4 | **25.8** | **0.0** | 420 | 103 / 179 | **19.6** |
- **Kept: no pieces ahead in the shared heap** (default 0 now). fps equal: the card is at 97% (FSR 4.1 costs about 3 fps against 3.1's 34.5).
- Looked at, no gain to be had: textures that go finer and coarser standing still (12 a second each way) are nearly all still on the card (1 MB/s read); the 150 textures in the title's own memory: 190 loads a second, 1.2 MB a frame, 4% of one thread.
- Written, not flown: `LARP_PC_SPARE_HEAP` (the 563 MiB heap costs nothing until written; `=0` as before), `LARP_PC_IN_PLACE=1` (buffers both use that the card only reads get copies on the card instead of being read over the bus: 17 MB in 170 buffers), `render/spilled.rs` (spills of every pipeline by AMD's analyzer interface in one process).
- `work\scenes.toml`: nine distant places with hard changes, to have the stutters of new scenes at will.
- Bogdy's version of our work: branch `port/radeon-work` in `runners\bogdy\with-our-work`, three-way merge from Hustler beta 7 (30 files clean, 24 new, 54 with 296 conflicts), a helper works on it.

## 2026-12-28 20:10 - SPILLS OF ALL PROGRAMS, from the driver's own cache; four of seven cured
- **`tools\spillcache` (Rust) + `scripts\spill_who.py`: AMD's cache file `AppData\Local\AMD\DxcCache\3b779ae5…a4a986a3…parc` has every pipeline the driver ever compiled for the game as LZ4 blocks of ELFs, with registers, wave size, group memory and scratch per stage. 148,602 pipelines read in 4.8 s, no driver, no compiling, may run beside a game.** The program's hash there is the DXIL container's own digest (bytes 4 to 20, the two halves swapped). Before: `spill_all.py` 0.8 a second. Own counter by AMD's analyzer interface (`render/spilled.rs`, `loop-fly\spills.sh`): 10 a second, for programs not compiled yet; the installed driver knows version 3 of it, no mesh programs; RGA's own library knows 4 but no RX 6000 any more.
- **Result for v7k.pack: 7 programs spill, all compute, all in groups of 1,024 or 512 threads. None of 7,359 pixel, 3,801 mesh, 610 vertex and 2,529 other compute programs the game has compiled does.** All 2,682 compute programs of the pack counted besides: the same 7.
- Why: the driver runs groups on one unit (never on the pair, `wgp_mode` 0 in all 19,756) and all of a group at once: 1,024 threads leave 64 registers, 512 leave 128. No exception among 272.
- **Cured by another profile (80 forms each tried): 6b82bc7d, bc1eb831, ce9bffef, 1d434307: 0 bytes.** In `bin\direct\wide-nospill` (= `wide-tiles` + these four; `LARP_PC_RENDER_SWAP`). In the game since 20:01, no lap to judge by yet.
- Left: b33d6539 768 B, eeed82b8 224 B (hits: one ray against a mesh's triangles, then a knock-out round over all 1,024 threads; run once a hit), 6832a9da 48 B. 88 switches of the translator each tried alone: nothing. Way: 256 threads that do four each (the parts between the barriers are apart from each other). No gain to be expected; the card's time of them was never in a list.
- **Jump route `work\scenes.toml`** (nine distant places, hard changes): new build 648D29F2, one lap of 49 s: **no frame over 50 ms, the longest 32**. v8d on the same route is flying now. (7 laps in one start: the second lost the camera at the third change.)
- Budgets of streamed data (`scripts\budgets.py`): textures 776 of 1,855 MiB, nothing near its limit.

## 2026-12-28 20:25 - Spills: 1,200 bytes in seven programs down to 32 in one; the jump route, old build against new
- **b33d6539 (768 B) and eeed82b8 (224 B): 0 now**, by `scripts/improve/direct/fewer_threads.py` (branch `work/bogdy-ports`, c2301f50): 256 threads that do four each, 128 and 115 registers. It checks the shape of the program and that nothing which differs from thread to thread goes past a barrier but through the group's memory. **Same results: `scripts\dxil_run.py` (new: runs a DXIL listing thread by thread in Python on made-up buffers) gave the same writes and the same 8,192 words of the group in 148 scenes, 20 of them with a hit.** Not seen in the game yet (needs a shot).
- 6832a9da: 48 -> 32 B (AggressiveRemat); 59 forms, 40 other orders of its blocks (`less_waiting.py`): none lower, the driver orders anew. Way left: 512 threads that do two each, over four barriers with atomics.
- All in `bin\direct\wide-nospill` (40 files: the 14 readers of wide-tiles and these seven, with their bindings).
- **Jump route, 2 starts each: v8d (full LTO) 34.1 fps, longest 210 and 43 ms; build 648D29F2 (quick) 33.4 fps, longest 83 and 87.** v8d once 190 + 67 ms at the first change, once nothing over 50; the new one 60 to 65 ms at the first change each time. By the loop's count of real frames over 50 ms: 1.5 against 7.5, 1% low 21.8 against 18.3. **So the new build is not proven better at scene changes**; full against quick build besides. Now flying: the new switches on and off in one build (`scenes3`).

## 2026-12-28 20:34 - No program of the pack spills any more; what makes the new build stop at scene changes; files are read twice as fast on a busy processor
- **6832a9da: 48 -> 0 B** (`fewer_threads_row.py`, 0894c545: 512 threads that do two each, four parts). Same writes as the original in 60 made-up scenes with `scripts\dxil_run.py` (`WIDE=1`, 150 of 189 blocks reached in 12 of them). **All seven are at 0 now**: `bin\direct\wide-nospill` (42 files). The last three (b33d, eeed, 6832) have not been looked at in the game yet.
- **Jump route, build 648D29F2 (quick), 2 starts each, 4K from 1080, XeSS 2x, 2.30 GHz:** n (as it is) 33.5 fps, 1% low 18.3, 9.5 frames over 50 ms, 330 ms CPU, 92 W CPU, 183 W card, 19.1 GB; **o (today's four switches off) 34.0, 24.2, 1.0, 347 ms, 97 W, 179 W, 19.3 GB**; i (`LARP_PC_IN_PLACE=1`) 33.5, 17.8, 8.5: no gain, stays off. In the long frames of n the threads slept 612 ms for the card, in those of o 26. Suspect: at most 4 ray structures at once. Flying now, one by one (`scenes4`, build 40C06704).
- **Reads (port 6 of BOGDY-PORTS): 8 readers with 36 busy threads beside them 310 -> 690 MB/s, slowest hundredth 8 -> 0.45 ms; nobody busy 800 -> 1,080 MB/s** (off the game, story000.rpf). In 40C06704.
- Port 8: the fading programs' list and the wait for windows far away are in ours already (ours has one more kind); pool 14 against their 46 MiB, ours took 12.4 at the most.

## 2026-12-28 21:10 - The seven cured programs are proven on the card; 16 ray structures at once; the Bogdy version compiles
- **Same results on the RX 6800** (new test `both_forms_write_the_same`, `render/same.rs`; scenes made by `scripts\dxil_run.py` with `MEM=<file>`): b33d 337 scenes, eeed 426, 6832 48 (its triangles never came up there), all the same. In the interpreter without memory limits 6832: 456 scenes the same, 32 with triangles collected. For eeed and 6832 both forms had their numbers for the heap cut to 12 bits: with made-up memory the driver reads entries ahead of the question whether they are wanted, and **the original stopped the card, too** (0x887A0006, twice, nothing lost).
- **Jump route `scenes4`, build 40C06704 (quick), 4K from 1080, XeSS 2x, 2.30 GHz, LARGE_HEAP 1024:** n (4 at once) 33.4 fps, 1% low 17.9, 8.5 frames over 50 ms, 337 ms CPU, 92 W CPU, 180 W card, 14.6 GB; **a (16 at once) 34.2, 22.5, 2.5, 325 ms, 92 W, 177 W, 13.7 GB**; r (no limit, one lap, turbo not the same) 34.0, 23.8, 2.0. 16 is the default now (19b4de8a). One lap was thrown away by the test tool because my scene maker loaded the processor: nothing heavy beside laps.
- **Bogdy version:** `runners\bogdy\with-our-work`, branch `port/radeon-work`, 14 commits, notes in `runners\bogdy\PORT-NOTES.md`. Compiles, 1,056 of 1,058 unit tests without a card (the two fail in theirs as well). Not run in the game yet. Its doubt about our `store.rs` (two textures under one key) is not a real one: the key holds 64 bits of the file's name, its size, time and place.
- Full build v8i (16be7931) runs since 20:54.

## 2026-12-28 21:50 - v8i is the play build
- **v8i (1F7FE9BE, fat LTO of 16be7931, branch `work/bogdy-ports`) with `bin\direct\wide-nospill`, starts by `PrivateBuildV8\bin\manual.ps1`** (the one before: `cache\manual-before-v8i.ps1`, or `-Exe v8g.exe`). `-Record`: the last minute in memory, written when the picture stands still.
- **lap-day, 4K from 1080, FSR 4.1, XeSS 2x, 2.30 GHz, 2 starts each: v8i 31.8 fps, 1% low 27.4, 0.1% low 24.2, longest 42 ms, 0 frames over 50 ms, 358 ms CPU, 91 W CPU, 179 W card, 14.2 GB RAM; v8g (quick build, wide-tiles) 31.6, 22.9, 16.5, 61, 4.0, 379, 92, 179, 14.9.** (Full against quick build: part of it.)
- Jump route: v8i 34.2 fps, 1% low 24.3, longest 74 and 78 ms, 1.5 frames over 50; v8g 34.2, 25.3, 45, 0. The long ones of v8i are two in a row at one hard cut (287 to 438 textures and 1,200 to 1,770 buffers made in 54 ms each).
- Pictures of v8i at eight places of that route (`cache\shots-v8i`): nothing wrong seen; not the same moments as those of v8g, so not laid over each other.
- No corrected memory error since 18:46, with four builds in between.
- Bogdy version: built (`runners\bogdy\port-tools\build.sh`, quick), first start 21:50, apart from everything in `runners\bogdy\run` (copy of the save of 19:06).

## 2026-12-28 22:55 - The Bogdy version runs; one freeze in its first session; the first comparison was not valid
- `runners\bogdy\run\start.ps1` (`-Which ours|theirs`, `-Scene <file>`), `try.ps1`, everything of it in that folder; First start: 26,422 programs converted in 1.5 min, 111,597 pipelines made in 7 min, then starts take under a minute.
- **First session (nothing compiled yet): the picture stood still for good at frame 1193**, a second after "pipelines were being made for 208 s ... they are there now"; card idle, two threads' worth of processor. Not seen again in 5 sessions with everything compiled, among them one with an empty cache folder (the driver still had all). Whether their untouched version does the same is not known. To be found with a program name the driver does not know (build with symbols in `runners\bogdy\sym`, cdb is installed).
- Eight places, 12 s each, 4K from 1080, FSR, XeSS 2x: theirs 24.3 and 24.5 fps, ours 25.6 and 25.9. **NOT VALID: the camera looked another way in each run.** Being repeated with a fixed camera (`fixed.txt`).
- Their scene words `empty` and `player hide` with a `go` behind them crash the game, in theirs as well (victory-amd.exe+0x26786a4).

## 2026-12-29 00:10 - The owner's freeze in play (v8i; v8g has the same code): my pause fix held the world during the game's own saves
- The owner: the picture freezes while the frame times on the graph drop to half; twice in one session.
- Cause: `title_opt/save_page.rs` held the world for entries of the save queue of kind 0xB and 0xC. 0xC is the title's OWN save (once a minute), not the page for loading: 23 of 24 holds in the logs were 0xC, in laps without any menu; the Bogdy flights had one a minute, 0.8 to 1.0 s each. The one 0xB was the save page I had opened.
- Why no test saw it: the first own save comes about when a lap ends, and at log level `warn` (play) the line is not written.
- Now: `LARP_SAVE_PAGE_STILL=0` in V8 `bin\manual.ps1` (the card works behind the save page again). Old script: `cache\manual-before-savepage-20261229.ps1`.
- Source, both versions, NOT compiled, NOT committed, not tested: only kind 0xB, and only within 120 looks after the pause menu was there.
- To check a change of play: a drive of at least 3 minutes, so that two own saves fall into it, and look for "stands still" in an info log. `victory-cache\scripts\still_switch.py <pid> <title base>` reads the switch of a running game.
- First session of the Bogdy version: 250 s and 202 s -> 40 s (lighting programs compiled side by side as soon as described, `tiled_lighting.rs`, 18 threads in place of 8); then a second stop at the studio's 30 programs, covered in the build `cold-four`, whose flight was cut off for the owner's game. Uncommitted.
- Fixed camera, eight places, 4K from 1080: theirs 24.3 and 24.2, ours 25.8 (one clean run; the other had one 8 s compile stop at q7). Pictures the same but for traffic and leaves.
- Spills of THEIR pack: 96 program sets; `run\nospill` has 55 compute programs that do not spill (6 cured, 49 from our pack with their own binding data; the loader reads `.bindings` now). Not tried in the game.
- 00:27: v8j (772EBEC7, fat LTO of 5c71f31d, 10 min on two cores) is in manual.ps1 since the owner closed the game; not run in the game yet.

## 2026-12-29 01:20 - Tester package for RX 7900 XTX, 6700 XT and 6600; one spill is still there; our traces had no function names
- **CORRECTION to 12/28 20:10 and 20:34: 1d434307 (trails of decals) still keeps 16 bytes a thread in the card's memory in the form we play with** (`w64-AggressiveSinkRemat`; `regs.py`, installed driver, 38 forms counted). The forms for 32 lanes have 0 (`w32-NoFixedRemat`, 128 registers, 8 waves of 32: as many lanes as now). The other six are at 0. To do: that form into `wide-nospill`, picture, lap.
- **`make_pack.py` makes the seven as well now** (branch `work/bogdy-ports`): all 42 files of `wide-nospill` byte for byte the same. 6832a9da needs `AggressiveRemat` first, then 512 threads.
- **`v8a.pdb` to `v8j.pdb` are never found by a trace: the program asks for `vodka.pdb`.** With that name 3,001 of 3,001 addresses have names. Rename (or copy) before the next trace.
- Package: `to-team\v8j-testers-20261229`.

## 2026-12-29 01:42 - Tester zip done; where the card's 28.8 ms go; Microsoft's optimizer over our shaders; a bench for all forms at once
- **`to-team\v8j-testers-20261229.zip`** (240 MB, sha256 2ca9e6f8...). Tried from a clean copy: setup, prepare steps 2 and 3 (all 101,264 pipelines), play refuses without them, collect. NOT tried: step 1 (its two drives) and play from there. A bug that would have stopped every tester was found so (190 MB asked for, the list has 188). RX 7000 files made completely (27,848 programs), never drawn with.
- **Card time, 15 flights of 12/29 (28,200 frames, 4K from 1080, FSR 4.1, XeSS 2x): worked 28.8 of 30.7 ms.** `scripts\card_rank.py`. Draws about 10 (5.2 the main pass), our own lists 4.4 (FSR 4.1 most of it), structures for rays 2.7, compute about 11 in some 700 kinds, the largest 0.47: nothing single to win there, only many small ones.
- **"Like C without clang?" No: `scripts\dxopt.py` runs Microsoft's optimizer over finished programs (never tried before). 60 dearest, 7 pass lists: all valid, AMD's machine code only 0.4 to 0.8% shorter: the driver does it by itself.** Exception: 39f0e9ae (CS_ScreenProbes_ActivateRays, 0.06 to 0.07 ms) 187 -> 94 KB of code, 112 -> 93 registers.
- **AMD on registers (GPUOpen, "Occupancy explained"): more waves can make a shader SLOWER (they push each other out of the caches); they help only one that waits for memory with registers as its limit.** Fits our 3 of 26.
- **Bench for forms (`render/forms.rs`, `LARP_PC_FORMS`; build9, quick, 042cff0e):** `make_forms.py` (20 settings of the translator), `opt_all.py` (7 pass lists), `bench_forms.py`, start `loop-fly\forms-fly.ps1` (three standing places, 2 x 12 min), read `bench_read.py`. Not flown.
- Vodka Continued's `main` of today: all its shader replacements are in ours; 34fb51b8 is ours on purpose, 456f02b5 is one more. Six more on `next-release` are for NVIDIA's structures only.

## 2026-12-29 03:05 - Shader bench, two rounds; mesh programs that write once; copies standing still
- **Round one** (runs 20261229T050550Z, 051053Z, 051638Z; paused and compiling stretches left out by `bench_read.py`): 4,926 forms of 389 compute programs timed on the card; 124 have a surely faster one. Whole settings for all: `opt-jump` (Microsoft's optimizer) -0.11 ms, most register settings +0.02 to +0.11 ms: fewer registers is not faster by itself.
- **Round two** (`bench_two.py`, 280 pairs, standing): the 51 best at once -0.065 +-0.029 ms of the card's 23 ms; by program 28 hold up, -0.115 ms; 6 slower. Promised had been -0.265: picked as best of many. Largest: 191ecaed -0.030 (opt-jump), 39f0e9ae -0.013 (opt-comb), fd465200 -0.011.
- **`LARP_MESH_ONCE=1`** (commit 6bd293ba, find of cokko22/Heatwave, pass from Xiaohu 4.0.3): all 6,762 mesh programs made anew (`to-team\mesh-pack`); in the driver's cache, 141 programs: group memory 12,963 -> 1,024 bytes, registers 64.2 -> 64.1, code +0.7%. RGA cannot compile mesh programs with this driver; the way is a compile by the game and `spillcache.exe` over `%LOCALAPPDATA%\AMD\DxcCache`.
- **Pictures** (`pics_cmp.py`, two standing places by day, 2560x1440 grabs): no difference but traffic, clouds, palms and the moving sun shadow. Not looked at: night, rain, indoors.
- **Copies, standing still** (`copies_still.py`, run 051638Z): 2.35 MiB a frame go, 11.8 are spared: changed pieces 0.64, buffers the card writes 0.58, where the card wrote near 0.49, at the making 0.42, small and others 0.08.
- Trap: `loop.ps1 ab A B -Starts 0` flies B, not A.

## 2026-12-29 03:20 - Mesh programs that write once, and the 28 winners: no gain to be seen on the RX 6800
- Six short starts, two for each set, route pics3 (two standing places), fixed 2.30 GHz (stand.out; runs 20261229T060513Z to 061628Z). The card's work, ms, two starts each: first place old 28.51 28.70, mesh 28.32 28.45, all 28.61 28.80; second place old 27.61 27.77, mesh 27.73 27.49, all 27.63 27.54. Between two starts of the same set lie up to 0.24 ms: nothing here is larger.
- fps 33.1 old, 33.2 mesh, 33.2 all; 1% low 25.7 in all three; 0.1% 20.2, 20.2, 19.1; processor 55 to 56 W, card 179 to 181 W.
- By kind of target (`draws_cmp.py`): shadows and depth alone, nearly only triangles, 1.70 old against 1.79 mesh in one place, 1.11 against 1.12 in the other. So group memory (13 KB to 1 KB) is not what holds the RX 6800 up in these scenes. `LARP_MESH_ONCE` stays off; the pack in `to-team\mesh-pack` is kept for scenes with more triangles.
- No full laps flown for it: they show less than the card's own clock.

## 2026-12-29 03:38 - Copies standing still: the card's writes by page; what is left, by name
- **`LARP_PC_KNOWN_CARD_PAGES`** (on; 0 live as before): where the card may write is remembered for each 4 KiB, not each 64. "Where the card wrote" 0.483 -> 0.020 MiB a frame (run 20261229T062648Z against 051638Z, both standing; not the same places). `LARP_PC_KNOWN_CHECK=1` in that flight: 1,682,536 pieces of 256 bytes read back from the card, 0 others than sent.
- Census with five callers, bind and flags (`census_read.py`), KiB a frame, first 25 s at a place: models made as they stream in 870 (0x4ec5496, 45% of the bytes had been there before; a minute later the whole "at the making" is 0.23 MiB); transforms 434 (0x16f0426, really new; 323 in pieces of 64 bytes); objects for rays 363 (219 new); 0x527ad3f 184 (card writes it; 144 are nought); 0x16f0544 144 (all new); three rows of texels at 0xc1e928 150, the same every frame.
- Those rows now go through the marks as well (not flown yet).
- `LARP_PC_EXACT_WAITS=1` written (live, off): the engine's waits as it says them; port of Xiaohu 4.0.3's `waits.rs`. A frame has 197 waits for programs alone and 278 with layouts, 104 for everything, 183 for layouts only.
- A test had been broken since 8e94c526 (the fake image had no code at the three calls of counted lists); repaired. The branch for the pull request has neither.

## 2026-12-29 03:50 - Exact waits: -0.13 ms; copies 1.60 MiB (commit af3abb3b on work/bogdy-ports)
- Turned every 6 s in one standing flight (`live-turns.ps1`, `turns_read.py`; run 20261229T064035Z, build12, 33 triples): the card works -0.127 +-0.030 ms, the frame -0.111 +-0.033; compute -0.275, copies +0.048, draws +0.066 (work that now runs side by side is counted in both). 32.9 fps, 1% 28.1.
- 28 grabs of the world by day, on and off by turns: no flash, brightness within 1.5% of the neighbour. They lie 0.1 to 0.4 s behind a turn and 6 s apart: a short flash could be missed. Night, rain, indoors and driving not looked at: stays off.
- Copies, median of that flight: 1.60 MiB a frame (2.18 before); "at the making" 0.20.
- Tests: 84 of the renderer's pass with exact waits on; the hooks' test repaired and passes.

## 2026-12-29 04:16 - v8k (F479BD0C, fat LTO of af3abb3b, 13 min on all cores) against v8j: the same speed
- lap-day, 4K from 1080, FSR 4.1, XeSS 2x, 2.30 GHz, 3 counted starts each: **v8j 32.1 fps, 1% low 27.8, 0.1% low 23.7, longest 43 ms (worst 52), 352 ms CPU, 90 W CPU, 181 W card, 13.9 GB RAM; v8k 32.1, 27.9, 25.5, 39 (41), 353, 90, 181, 13.8.** Only the 0.1% low differs, and that is one lap of v8j.
- Our own 4.33 ms of card time a frame are one thing: FSR 4.1.

## 2026-12-29 04:23 - v8k is in manual.ps1
- Two flights with `LARP_PC_KNOWN_CHECK=1`: lap-day (31.8 fps, 1% 25.8, longest 42 ms; 1,104,272 pieces read back) and stand3s, 4 minutes (32.9, 27.6, 66 ms; 5,053,163): 0 others than sent, no error lines.
- `bin\manual.ps1` starts v8k.exe; before: `cache\manual-before-v8k.ps1`, or `.\manual.ps1 -Exe v8j.exe`. Not started through manual.ps1 yet. Saves were not written in these flights (the test tool blocks them); the code for saves is v8j's.
- Off in it: `LARP_PC_EXACT_WAITS`, `LARP_MESH_ONCE`. Not in it: the 28 forms and the cure of 1d434307 (16 bytes).
- Next: FSR 4.1 (4.33 ms a frame, the largest single thing of ours); exact waits by night, in rain and driving.

## 2026-12-29 10:36 - FSR 4.1: the same picture in 0.4 ms less (commit ba2668e3, `work/bogdy-ports`, local)
- **Off the game, 1920x1080 to 3840x2160, the engine's output format, RX 6800: 3.93 -> 3.53 ms (-10%), the same bits** (60 frames, old and new in turns frame by frame, `victory-cache\scripts\fsr_ab.sh`, 6 s a run).
- **In the game (quick build, `pics3`, standing, 4K from 1080, FSR 4.1, XeSS 2x, 3 counted starts each): 33.0 -> 33.4 fps, 1% low 25.8 -> 26.2, 0.1% 20.2 -> 20.8, longest 54 -> 52 ms, 308 -> 307 ms CPU, 86 W, card 29.3 -> 28.9 ms, 181 -> 179 W, 13.5 GB RAM.** Every new start above every old one (32.8 to 33.1 against 33.4 to 33.5). The tool says the processor's clock was 9% apart between laps (2.24 / 2.30 GHz); the card was the limit in all.
- Where FSR's time goes: 28 passes; first 0.6, last 1.0, network 2.4. The network runs at the card's full rate of calculation, so only fewer instructions help. The last pass is held up by its 12 writes, not by what it works out.
- What helps: (1) its textures are marked for drawing, never drawn into, and so packed; without the mark -0.13 ms (0.3 with a half-float output). (2) The rounding between the network's steps in whole numbers (9 instructions -> 4 a value), proven for 8 million values at every scale: -12% a pass. (3) Waves of 64 threads for the network: 3 to 5% more, one pass 22%. (4) Fixed weights written into five passes.
- What does not: the deep passes with their loops undone (52 to 77 KB of code against 32 KB of instruction cache), one gather for nine depth reads (same bits, slower), texels shared between the last pass's four pixels (its writes hold it up).
- Tool: `prs\ports\scripts\improve\fsr\faster.py <folder of the library>` makes the 13 programs in 16 s from the DLL on this PC; nothing of AMD's is handed out. Only for 4K output with the performance weights; other sizes get (1) only. Notes: `victory-cache\fsr\NOTES.md`.
- Closed too: whole blocks written in the last pass (at most 0.006 ms once the textures are plain). Open: the same for 1440p output; textures of the engine marked both ways and used one way (`LARP_PC_BOTH_CENSUS=1`: 6 of 9 full-size r32u, 3 of 5 r11g11b10, 5 of 7 half-size ones are only written).
- **Where the card's 28.8 ms go now** (three new flights, 5,700 frames, `pics3`): rays, bounce light and reflections in compute 5.7; main draw pass 5.6; many small compute jobs 5.4; FSR 4.1 3.9; other draws 3.9; ray structures 1.6; depth and shadow draws 1.3; copies, clears, layouts 1.1; shadows and lights in compute 0.9; sky, fog, particles 0.6.

## 2026-12-29 10:52 - v8l (0BBB1D0A, fat LTO of ba2668e3): first lap, and the whole frame, processor and card
- `lap-day` driven, 4K from 1080, FSR 4.1, XeSS 2x, 2.30 GHz: **32.3 fps, 1% low 27.7, longest 39 ms** (one lap; a second with the trace on: 32.3, 27.9, 0.1% 25.6, 39 ms, 354 ms CPU, 92 W CPU, 177 W card, 14.3 GB RAM). 13 of FSR's 30 programs in the faster form, no error lines, pictures clean.
- **What a frame waits for (31.7 ms): the card 26.6; work of threads one after the other 2.9; screen, timer 2.** The processor does not hold the frame up.
- **The card, 29.6 ms at work of 31.2** (kinds overlap a little, sum 32.1): main draw pass 6.1; rays, bounce light, reflections in compute 6.0; small compute jobs 5.1 (233 kinds); other draws 4.1; FSR 4.1 3.8; ray structures 3.1 (1.6 standing); depth and shadow draws 1.3; copies, clears, layouts 1.1; shadows and lights in compute 0.9; sky, fog, water 0.6.
- **The processor, 354 ms over all threads** (shares of a 15 s trace, `victory-cache\scripts\trace_jobs.py`): the game's own code 184; our renderer 48 (recording 35, `Recorder::stage` alone 13); Windows 42 (file reads about 7); AMD's driver and D3D12 21; audio 14; our rewrites of the game's code 10; XeSS 3; the rest 32.
- Threads at work at once: 11 to 25 for 21 ms of the frame, two or fewer for 3.3 ms. The busiest workers do about 21 ms a frame each.

## 2026-12-29 10:58 - v8l is in manual.ps1
- 4 minutes and a half on `stand3s`: 33.0 fps, 1% low 28.3, longest 48 ms, no error lines, 16 pictures looked at in part, clean.
- `bin\manual.ps1` starts v8l.exe and `bin\fsr\faster` holds the 13 programs; before: `cache\manual-before-v8l.ps1`, or `.\manual.ps1 -Exe v8k.exe`. Not started through manual.ps1 yet. Saves were not written in these flights (the test tool blocks them); nothing in the code for saves was changed.

## 2026-12-29 12:15 - Programs with nothing to do cost 1.2 ms a frame: AMD's driver has their code fetched all the same
- **What it is:** each time the card changes its compute program, the driver has the whole code of the new one fetched first, run or not. Bench off the game (`dispatch_cost.rs`, `what_an_empty_dispatch_costs`): 4 KB of DXIL 0.36 us, 30 KB 0.97, 73 KB 2.5; the same program again 0.09. Roots cost nothing. Predication does not help, nor bundles, nor a direct dispatch of 0 groups; behind running work about half is hidden.
- **Where it hurts:** `CS_RaytracingResolve`, 253 programs of 156 KB machine code on the average (the largest 273 KB, the instruction cache holds 32). 894 dispatches a frame, 690 of them empty. Three stretches: water reflections (36 MB of code, 1 of 190 with work), probes and bounce light (63 MB, 95 of 253), glass reflections (36 MB, 15 of 190).
- **Upper bound** (153 always empty programs left out by name, live turns): -1.2 ms a frame.
- **Tried and dropped:** the same programs together and the busy ones first (exact): -0.04 +-0.04 ms, for the middle stretch hides its fetching behind work already, and the other two have no work to hide behind. Patch: `victory-cache\rays\held-back.patch`. "Do not unroll" on all loops: the machine code is the same size.
- **Built, `LARP_PC_ASLEEP=2` (off by default):** in the two reflection stretches a program without groups for 120 frames is not sent; it wakes 3 frames after it has some, and shows the sky's light until then. **Live turns, standing, 34 triples: card -0.86 +-0.04 ms, frame -0.84 +-0.04 (by the frames alone -0.87 +-0.06).** Left out 1,142,962, of which 156 would have had groups (329 groups). Driving laps are flying.
- **Correction:** the ray structures (3.1 ms in the table of 10:52) are built on the queue beside; the graphics queue hardly waits for them (12/28: 0.07 ms). They are not part of the frame's length.
- **Power as a gauge (the owner, 12/29):** other games fill the 200 W at once; 180 W at "99%" means the card waits for its own front end. What removes such waits should raise fps and watts together.
- **Driving (`lap-day`, 3 counted starts each, 2.30 GHz): sent 32.3 fps, 1% low 27.8, 0.1% 25.4, longest 39 ms, 370 ms CPU, 91 W, card 30.0 ms, 178 W; left out 33.2, 29.0, 27.2, 37, 366, 92, 29.3, 181 W.** Every lap with it above every lap without. About 170 of 498,000 left out would have had groups.
- **Microsoft knows this one:** the draft of "Work Lists" for Direct3D 12 (v0.85, 8/22/2026, microsoft.github.io/DirectX-Specs/d3d/WorkLists.html) says that one call for each program with a count of 0 for those that are not needed "can starve the GPU of useful work". Not to be had yet: "a preview ... some time in 2027".

## 2026-12-29 12:58 - My counter test most likely took the PC down (0x133 at 12:41:47)
- **What ran:** AMD's counter library (GPUPerfAPI, from PIX) streaming how full the card's units are. Off-game, begun and ended in one command list, it worked. In the game (build17, two lists, one frame apart) the first try timed out and the second lost the card (12:38). The PC went down in the minute of the off-game test that repeated just that.
- **Why the undervolt is not the first suspect:** 0x133 is a driver that held a processor too long; the crashes of 12/21 and 12/28 were 0x124 with a cache error, and there is no such error today. 13 corrected PCI Express errors of the card between 12:38 and 12:42, none earlier in the hour. No dump was written, so this is timing, not proof. (0x133 was seen on 12/08 as well.)
- **Rule:** no streamed counters begun in one list and ended in another, in the game or off it. The code is out of the tree: `victory-cache\rays\units-held-back`, with `DO-NOT-RUN.md`; both scripts that started it refuse. Nothing of it was committed or is in a play build.
- **Joining all draws regardless of pixel data (upper bound, build16):** lost the card at once, no number. Dropped.
- **After the crash:** v8l and both larp-134 files unchanged (sha256), repository whole, save folder there. The owner set the core's undervolt from -50 to -30 mV at about 12:58.

## 2026-12-29 13:18 - Joined draws with the pixel half in a loop: cheap by AMD's compiler, 97% of the draws can have it (offline, not in the renderer yet)
- **What stands in the way today** (written frame `sheet1\f-2-list.txt`, all lists): 9,430 mesh draws are 6,547 calls; three of four runs end because the pixel program's own values differ. With those in a row too, sorted 64 at a time, 16 draws a call at most: **1,211 calls**. 2,493 of the draws are empty.
- **The way 12/27 left untried:** the whole pixel program in a loop that takes one draw at a time (first lane's number, those with it do the work). Places and addresses are then the same for all lanes at work, so constants stay scalar reads. (By row without the loop, 12/27: 14-24 vector reads more, registers 37 -> 64: lost.)
- **Made and validated** (`victory-cache\joinps`: `join_ps.py`, `try.py`): 188 of 188 mesh, 183 of 199 pixel programs, 6,833 of 7,045 draws with a pixel program. Not: those that write buffers.
- **AMD's compiler** (rga, gfx1030, stand-in vertex program, `cost3.py`, `told.py`), 14 programs with 3,139 draws, mean by draws: vector instructions 844 -> 857, vector registers 48 -> 52, vector memory reads 2 -> 2, scalar reads 62 -> 80, no new spills; 4 of 14 take more than 8 registers more. 7 programs the tool did not take in either form or with the stand-in.
- **Expected:** a call costs the front end about 0.6 us (bench); the first joining brought about half of what that promised, so about 1 ms a frame. An estimate, no time was measured.
- **Found on the way:** the extra value has to be marked as used in both signatures (`!{i32 3, i32 1}`), else Direct3D refuses the pipeline.
- **13:32, in the renderer** (local commit a46ad16e, `work/bogdy-ports`; quick build `loop-fly\build18`): second row for the pixel program, `LARP_PC_RUNS_PIXELS=0` (live) = as before. Forms of the whole pack in 2.5 minutes, `victory-cache\joinps\pack` (6,762 of 6,762 mesh programs, 6,744 hand the number on; 6,623 of 8,547 pixel programs; 1,059 more only lack a right flag word). AMD's driver made all 247 pairs tried (one in forty; 198 with the pixel rows). Picture test on the card, overlapping draws with other pixel values and sorted stacks: same picture, one call in place of two, two in place of four.
- **NOT flown yet:** no fps, no ms, no watts, no pictures of the game. `loop-fly\pixels-turns.ps1` is ready.
- **13:36 (fbd6e5b3, local):** the 1,059 are in: 7,682 of 8,547 pixel programs. AMD's driver made all 1,408 pairs tried that have a form (one in seven; 1,137 with the pixel rows, 271 without; 7 have no form and draw as ever). In the written frame the 1,218 joined calls hold nearly all empty draws: 124 calls would be wholly empty, against 2,493 empty draws today. Still not flown: waiting for the owner's word that the PC is free.

## 2026-12-29 13:58 - Joined draws with the pixel half, flown standing (stand3s, 4K output, 2.30 GHz, live switch by turns of 6 s)
- **Calls a frame: 3,301 -> 939** for 5,100 mesh draws (`scripts\runs_read.py`).
- **Two flights, 33 and 34 triples (build18):** card -0.296 +-0.055 and -0.252 +-0.065 ms, frame -0.288 and -0.246. Of that the main draw pass -0.70 and -0.55 +-0.04, compute -0.12; but the pass with depth alone +0.27 and +0.19, back to the layouts between lists +0.13 and +0.12, our own lists +0.10 and +0.09.
- **Why the depth pass lost:** its pixel programs are about 7 instructions, 17 with the loop, and few calls went away. They keep their usual form from build19 on (only with colour targets).
- **Not in these numbers:** what the loop itself costs, for the switch leaves the programs as they are. The driving laps (`pixels-drive.ps1`: old forms against new) tell.
- **Pictures clean** (`loop-fly\pixels-pair.png`, 22 shots): switched 3.1-4.8 to the next, same setting 3.9-6.1 to the one after; clouds, leaves, their shadows, cars.
- The second flight was meant for build19, but that build had failed and the old one flew again: a repeat.
- **Driving (`lap-day`, build19, 3 counted starts each, 2.30 GHz, reflections' empty programs left out in both):** old forms 33.2 fps, 1% low 29.0, 0.1% 26.1, longest 38 ms, 366 ms CPU, 94 W, card 29.3 ms, 182 W; **with pixel rows 33.5, 29.0, 25.3, 40, 357, 94, 29.0, 183 W**. Laps 33.4 33.5 33.4 against 33.2 33.1 33.3; draws 8.28 against 8.69 ms a frame. This holds the loop's own cost. Kept.
- **Today so far, same lap:** 32.3 fps, 370 ms CPU, 178 W -> 33.5, 357, 183.
- **Reflections left out, looked at on water (pics3, build19, by turns):** the river under the highway bridge: skipped to sent 8.1 and 7.2, skipped to skipped 8.7 (ripples): the same picture. Port with boat: only a sent shot there. No close-up of glass. The odd shot at 14:10:20 is the test camera racing 1 km in 1.4 s between two places.
- **Play build v8m begun** (47c3574e, fat LTO), with forms made from `v7k.pack` (`bin\direct\v7k-rows.runs/.pixels/.reads`).

## 2026-12-29 14:50 - Play build v8m (F3E3B8DE, fat LTO of 47c3574e), in manual.ps1
- **Against v8l with the play pack** (`lap-day`, 3 counted starts each, 2.30 GHz, 4K output, FSR performance, XeSS 2x): v8l 32.5 fps, 1% low 28.1, 0.1% 25.1, longest 40 ms, 348 ms CPU, 92 W, card 29.8 ms, 179 W; **v8m 33.6, 29.0, 24.8, 40, 337, 92, 28.8, 184 W**. Laps 33.7 33.6 33.6 against 32.5 32.5 32.6.
- **Long flight** (stand3s, 270 s in the world): 34.4 fps, 1% low 29.1, longest 53 ms, no error, card not lost, 48.7 million mesh draws in 10.5 million calls. Pictures clean.
- **Corrected memory or PCI Express errors since the restart:** none in Windows' log.
- **Not tested:** saving (the test tool blocks saves), night, rain, indoors, a glass front close up, a start through `manual.ps1` itself.
- **Back:** `.\manual.ps1 -Exe v8l.exe`, or `cache\manual-before-v8m.ps1`.
- **Next for the 200 W:** FSR (3.5 ms) stands alone at the end of each frame, with about 80 small steps behind it that need its result; laid over the next frame's first draws it would fill the card's units. Changes the order between frames: design first.

## 2026-12-29 15:36 - The needless waits between small programs are not what holds the card back; FSR beside the next frame's first draws would be
- **Where the next frame's lists are when FSR runs** (`lists-fly.ps1`, `lists_ahead.py`, run of 14:55): its first 12 lists are at the card 13 ms before. No delay for the player from an overlap.
- **`LARP_PC_FRESH`** (live, off): the first use of a texture in a segment waits for nothing (states 5 shaders, 14 targets, 15 depth, 25 copied into). Off the game 60 small programs 22 -> 2.5 us each. In the game, by turns: shaders alone +0.03 +-0.05 ms (36 triples); all four with `LARP_PC_EXACT_WAITS=1` **-0.05 +-0.04 ms** (32 triples; compute -0.21, draws +0.11). The estimate from the written frame (-1.2 ms) was far too high: it adds up programs that share the card anyway.
- **AMD's guide says the same of small dispatches: better on the graphics queue than on a compute queue.**
- **Off the game (`what_an_upscaling_takes_beside_drawing`)**: FSR 3.84 ms, on a compute queue 4.18; 2.3 ms of small draws beside it: 4.26 in all (5.87 behind one another). Two frames with the handover to a second drawing queue: next frame's beginning 0.5 / 1 / 2 / 3 ms -> +0.07 / -0.37 / **-1.19** / -1.84 ms. The end's queue at high priority: no difference.
- **The game's next frame has 2.07 ms before its first rays.**

## 2026-12-29 16:15 - FSR beside the next frame's first draws (`LARP_PC_UPSCALE_BESIDE=1`): 33.6 -> 34.3 fps, 182 -> 187 W
- **How:** FSR on a compute queue of its own; the frame's end and the present on a second drawing queue; the graphics queue goes on with the next frame's first batch (14 lists, about 4.5 ms: depth, culling, shadows, skinning, surfaces) and waits for the end before its second. The owner's idea (frame N+1's draws beside frame N's FSR). The engine is told that a frame is through only when all three queues are.
- **Standing, by turns** (33 pairs, build21 913538f8): **frame -0.83 +-0.05 ms**. "The card works" in that table is the graphics queue alone now: use the frame's length.
- **Driving** (`lap-day`, build22 29EB307D, 3 + 3 laps, 2.30 GHz): off 33.6 fps, 1% low 28.1, 0.1% 22.7, longest 45 ms, 355 ms CPU, 94 W, 182 W card; **over 34.3, 29.0, 25.8, 39, 358, 95, 187 W**. Laps 34.3 34.3 34.3 against 33.7 33.6 33.6. No error, card not lost.
- **What the two frames share, in the order lists really ran** (`clash2.py`; the first line of a written frame has it, the file itself is in the order of numbers): the depth (the end reads the copy made for generated pictures instead), two tone curves (one frame newer), the exposure in the next frame's first draws (one frame older).
- **Tests:** `the_next_frame_begins_beside_an_upscaling_and_waits_for_the_end_of_the_one_before` (20 rounds, four ways to end it), 39 others pass with Direct3D's checks.
- **Only with generated pictures on** (XeSS or FSR): without them it is as before.

## 2026-12-29 16:30 - The chain of what needs what, in the order the lists RAN (`chain2.py`, replaces the table of 15:00, which had the lists in the order of their numbers)
- Draws 9.4 ms, compute 13.5 ms in 84 stretches. **Of the longer ones 1.44 ms in 7 stretches have draws beside them they do not depend on** (culling 0.27, light clusters and fog 0.25, sky 0.22, wind 0.20, hair and skin 0.18 and others: all at the frame's beginning).
- **The big ones are one real chain:** irradiance cache 2.53 + 1.94 ms, rays of the scene 1.03 + 0.64, probes 0.78, volumes 0.51: each reads what the one before wrote, and the first needs the surfaces. No order within the frame puts them beside draws; only the next frame's draws are free by then, as with FSR.
- Dependencies are by 4 KiB of buffers, so some may be none.

