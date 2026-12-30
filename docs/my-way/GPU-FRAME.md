# The graphics card's frame: take it apart, overlap it, prove it

For people and agents who start from zero. It says how to see what the card does in a frame, how to find work that can run at the same time, and how to prove that a changed order draws the same picture.

Read first, not repeated here: [AGENT-GUIDE](../improvement-loop/AGENT-GUIDE.md) (how to work), [FINDINGS](../improvement-loop/FINDINGS.md) (what helped), [WAIT-CHAIN](../improvement-loop/WAIT-CHAIN.md) (the processor's side), [SWITCHES](../improvement-loop/SWITCHES.md), [RADEON-NATIVE](../improvement-loop/RADEON-NATIVE.md) (how to turn this renderer on).

**Where the numbers come from.** One PC: RX 6800 16 GB (RDNA 2), driver 32.0.21045.35002, an 18-core Xeon held at 2.30 GHz. All dates are December 2026. Unless a row says otherwise: Radeon native renderer (`LARP_DIRECT=1`), 3840x2160 output from 1080 lines, FSR 4.1 performance, XeSS frame generation 2x, by day. No other card was measured. "fps" are the game's own frames, without generated pictures.

| Word | Meaning here |
|---|---|
| queue | a line of work for the card. *Graphics* can draw and compute, *compute* only computes, *copy* only copies |
| list | a command list: a recorded packet of work. A frame by day has about 50 |
| dispatch, job | one start of a compute program |
| pass | draws or jobs that belong together |
| barrier, wait | "go on only when that is finished" |
| fence, hand-over | how one queue waits for another |
| standing / driving | camera still at a fixed place / a fixed route through the city |
| by turns | one start of the game, a switch flips every 6 s, neighbours in time are compared |
| quick / full build | without / with link-time optimization. Compare only like with like |

Scripts are in `tools/frame/` and `tools/measure/`. They call each other by bare file name: **run them inside their folder.** `<work>` is your results folder; replace `@WORK@` in a script with your own path. Most of the frame scripts import `collide.py`, which reads a written-down frame; it needs your own list of program names (`shader-names.txt`) and the table from `slots_written.py`. Some scripts have texture numbers written in (`tex863` in `clash2.py`, `tex32` in `cut_at.py`). Those numbers change with every start of the game; set them again.

## 1. Break a frame down

### How

1. **Turn the card's clock on.** `LARP_PC_RENDER_TIMES=1` (the loop sets it). The renderer writes a timestamp wherever the kind of work changes (`crates/hustler-pc/src/render/clock.rs`). Each report in the log says `the graphics queue worked X ms of Y in N lists`, then each kind with its ms, then the same for the compute queue.
2. More detail: `LARP_PC_RENDER_TIMES_NAMED=900` names all kinds, `LARP_PC_RENDER_EVERY=30` reports every 30 frames instead of 300.
3. One line for each frame: `LARP_PC_RENDER_TIMES_FILE=<work>/frames.txt`. With `LARP_PC_RENDER_LISTS=1` also one line for each list: begun, closed, handed over, card begins, card ends.
4. Add up:

| Question | Script |
|---|---|
| Dearest programs over whole runs | `tools/measure/card_rank.py <n> <run>...` |
| Sum by system (rays, lights, sky ...) | `tools/measure/card_by_system.py`, `rays_rank.py` |
| What do slow frames have more of | `tools/measure/heavy_kinds.py`, `card_table.py` |
| Where does the graphics queue stand still, and why | `tools/measure/pause_where.py`, `pause_why.py` |
| All queues from a Windows trace | `tools/measure/card_frame.py`, `side_queues.py`, `gpu_gaps.py` |

### What a frame is made of

29 Dec, full build, driving by day, before the overlaps of parts 3 and 4. The card worked 29.6 ms of a frame of 31.2 ms. Kinds overlap a little, so the rows add up to 32.1.

| Part | ms | Queue |
|---|---|---|
| Main draw pass (surfaces, 5 or more targets) | 6.1 | graphics |
| Rays, bounce light, reflections, in compute | 6.0 | graphics |
| Small compute jobs, 233 kinds | 5.1 | graphics |
| Other draws | 4.1 | graphics |
| FSR 4.1 | 3.8 | graphics |
| Structures for rays (1.6 when standing) | 3.1 | **compute, beside** |
| Depth and shadow draws | 1.3 | graphics |
| Copies, clears, layouts | 1.1 | graphics |
| Shadows and lights in compute | 0.9 | graphics |
| Sky, fog, water | 0.6 | graphics |

**Correction made the same day:** the 3.1 ms of ray structures are not part of the frame's length. They are built on the queue beside, and the graphics queue waited only 0.07 ms a frame for them (28 Dec). Making them faster would hardly show.

No single program is large: the largest of some 700 compute kinds took 0.47 ms (15 flights, 29 Dec). So there is no one shader to fix. What is left is less work, or more at once.

### Gaps against work

- *Work* is the time in which a queue has something to run. *Gaps* are the rest. Ask who caused a gap: the processor (list handed over late), another queue (a fence), or our own unmeasured work.
- **An average hides the bad frames.** On 27 Dec the average gap at 4K was 0.17 ms, and we wrote "gaps closed". That was wrong for long frames: there the graphics queue stood still 8.6 ms, in usual ones 1.0. The work in them was the same (27.9 against 28.5 ms). About half of it was lists handed over late.
- **A gap of the same length in every frame is not a wait.** We found 0.54 ms behind the end of 99.6% of all frames. It was our own list for the present, without timestamps. Moved to a compute queue (`LARP_FG_LAYER=1`): 33.39 against 33.27 fps, nothing won. Still off.

### "Frame takes" against "card works"

`tools/measure/turns_read.py` prints both. **When queues overlap, believe only "frame takes".**

*Card works* is the graphics queue alone. Move 1 ms to another queue and it falls by 1 ms, also if the frame gets no shorter. Example, shadow maps beside lighting, 29 Dec, standing, 36 triples of turns, the same flight:

| | on against off |
|---|---|
| card works | -0.90 ms (+-0.04) |
| **frame takes** | **-0.23 ms (+-0.06)** |
| draws, summed | +0.17 |
| compute, summed | +0.44 |

The first row looks like four times the real gain. The last two rows show why the gain is small: both sides get slower when they share the card. Also, work of two kinds that overlaps on one queue counts for the later one, so a pass can look dearer only because its neighbour moved. (Our own log called this table's 21 to 24 ms "frames". They are the graphics queue's work; the frames took about 29 ms.)

`turns_frames.py` gives the frame's length from the pictures alone, without the card's clock, as a second opinion.

## 2. The queues

### What runs where

The engine gives its work to five queues: one for graphics and four for compute. Each is a Direct3D queue of its own here. We added three (`submit.rs`): one *beside* (ray structures, first lighting), one for the upscaler, and a second graphics queue for the end of a frame.

| Queue | Work |
|---|---|
| graphics | nearly everything of the game: draws, and almost all of its compute |
| the engine's four for compute | empty. Its own async compute is off here |
| beside (compute) | ray structures; first of the lighting with `LARP_PC_SHADOWS_BESIDE=1` |
| upscaler (compute), end (graphics) | only with `LARP_PC_UPSCALE_BESIDE=1` |
| XeSS (compute, high priority) | generated pictures, 6.2 ms in one packet (27 Dec trace) |
| copy | textures, mapping of memory. 0.7% busy in play (26 Dec) |

### Why the engine's order does not fit a PC

The order was made for a console. Measured differences:

- **Eight recording threads turn the engine's async compute off.** It has room for twelve recording contexts, and each thread would need a second one. So work meant for four queues stands in one line. Lending contexts worked but cost 1.0 to 1.4 fps. The table by kind of work is in [FINDINGS](../improvement-loop/FINDINGS.md#what-did-not-help).
- **An empty dispatch is not free.** AMD's PC driver has the whole code of a compute program fetched at each change of program, also for 0 groups: 0.36 us for a small program (4 KB), 2.5 us for a large one (73 KB). See below.
- **Each draw call costs before it draws:** about 600 ns if the card reads its numbers from memory. That is why joined draws helped.
- **Shadow maps stand in front of a small list they have nothing to do with.** On our graphics queue nothing runs beside them. Why the console does it so is not known.

### How many compute queues at once

Measured off the game on 27 Dec, one busy group of 6.6 ms for each queue (`queues_side.rs`):

- 4 normal compute queues run together, with or without drawing. The fifth waits for a whole packet.
- With **one high-priority** queue busy, only 2 normal ones run beside it. With three high ones, no normal one runs.
- This corrects our earlier note that two queues "share one engine". Any two run side by side.

Count before you add a queue. XeSS (high) + beside + upscaler is already the limit if all three are busy together.

### What a hand-over costs

| | Cost | Source |
|---|---|---|
| Work to another queue and back | about 0.5 ms | off the game, 29 Dec |
| FSR alone: graphics 3.84 ms, compute 4.18 ms | 0.34 ms | the same test |
| A border between two command lists | 20 to 32 us | off the game, 27 Dec |

So a piece of 0.3 ms is not worth a queue of its own. Look for more than 1 ms in one piece.

### Small jobs side by side: nothing

A frame has some hundreds of small jobs, many with a needless wait. It looked like 1.2 ms to win. In the game, by turns:

| Change | Card |
|---|---|
| First use of a texture waits for nothing (`LARP_PC_FRESH`), shaders only | +0.03 ms (+-0.05), 36 triples |
| All first uses, and `LARP_PC_EXACT_WAITS=1` | -0.05 ms (+-0.04), 32 triples |
| `LARP_PC_EXACT_WAITS=1` alone (another flight) | -0.13 ms (+-0.03), 33 triples |

Off the game, 60 such jobs went from 22 to 2.5 us each. The estimate was wrong because it added up jobs that share the card anyway. AMD's guide also says that small dispatches belong on the graphics queue. Both switches are off; exact waits were not looked at by night, in rain or indoors.

### Low power at 99% load means waiting

This card may use 200 W. At "99% busy" it used about 180 W. "Busy" only says that a queue has work; it does not say how much of the card is in use. In a session of 1 h 45 min on 29 Dec (701 readings with load over 90%):

- median 177 W, 5% below 162, 5% above 188, most 195;
- watts rose with the graphics queue's load: 150 W at 64%, 190 W at 95%;
- with the card already full (97% and more), 10% more load gave only 3 W.

So closing gaps alone will not fill the card. More has to run **at the same time**. Look at fps and watts together: a removed wait should raise both. But watts depend on scene and clock; compare them only on the same route.

**The best example, `LARP_PC_ASLEEP=2` (`asleep.rs`, off by default).** Of 894 ray resolve dispatches a frame, 690 were empty, and their programs average 156 KB of machine code. Programs for water and glass reflections that had no work for 120 frames are left out; one wakes 3 frames after it has work again. Until then that surface reflects the sky's light only. By turns, 34 triples: frame -0.84 ms (+-0.04). Driving, 3 starts each: 32.3 to 33.2 fps, 1% low 27.8 to 29.0, card 178 to 181 W. The upper bound, with 153 always empty programs left out by name, was -1.2 ms. Glass close up was not looked at.

## 3. FSR of frame N beside the first draws of frame N+1

`LARP_PC_UPSCALE_BESIDE=1`, off by default. Code: `submit.rs` (`upscale`, `at_the_end`). **The largest gain we got from the queues.**

**Idea.** FSR stood alone at the end of each frame for 3.5 ms. It keeps the calculating units busy and hardly anything else. The first draws of a frame are the opposite: depth and shadows, much geometry, little calculation.

**First questions, answered without building it:**

1. *Is the next frame there in time?* Yes: its first 12 lists were at the card 13 ms before FSR ran (`lists-fly.ps1`, `lists_ahead.py`). So the overlap adds no waiting for the player's input.
2. *Does the card gain?* Off the game (`what_an_upscaling_takes_beside_drawing`): FSR and 2.3 ms of draws took 4.26 ms side by side, 5.87 one after the other. For two whole frames it depends on how long the next frame's beginning is:

| Beginning of the next frame | 0.5 ms | 1 ms | 2 ms | 3 ms |
|---|---|---|---|---|
| both frames together | +0.07 | -0.37 | **-1.19** | -1.84 ms |

3. *What do both frames touch?* (`clash2.py`) Few things: the depth (the end of the frame reads the copy made for generated pictures instead), two tone curves (one frame newer), the exposure in the next frame's first draws (one frame older).

**How it runs.** FSR goes to a compute queue of its own. The rest of the frame and the present go to a second graphics queue. The first graphics queue goes on with the next frame's first batch (14 lists, about 4.5 ms) and waits for the end before its second. The engine hears that a frame is through only when all three queues are.

**Result, 29 Dec, quick builds:**

| | off | on |
|---|---|---|
| standing, by turns, 33 pairs: frame | | **-0.83 ms (+-0.05)** |
| driving, 3 laps each: fps | 33.6 | **34.3** |
| 1% low / 0.1% low | 28.1 / 22.7 | 29.0 / 25.8 |
| longest frame | 45 ms | 39 ms |
| processor a frame | 355 ms | 358 ms |
| card | 182 W | 187 W |

**Limits.** It works only with generated pictures on (XeSS or FSR); otherwise nothing changes. A higher priority for the end's queue gave nothing. A full build with it ran 3 h 22 min of play without an error of the renderer.

**What did not work: the same with the lighting.** Frame N's lighting beside frame N+1's first 14 lists clashes in 43 surfaces, 8 of them written by both, and in the lists of visible meshes that frame N still draws its shadows from (`clash3.py`). That gives wrong shapes, not only an old value. FSR had one surface to care for.

## 4. Shadow maps beside the first of the lighting

`LARP_PC_SHADOWS_BESIDE=1`, off by default. `order.rs` tells what a list is, `submit.rs` holds lists back and hands them out, `recorder.rs` marks and cuts them.

**What we found.** The engine's order: surfaces, shadow maps (4 lists, 1.8 ms of draws, nothing beside them), a small list that finishes the surfaces (decals, weather, water, 0.7 ms), lighting. The lighting waits for the **small list**, not for the shadow maps. If the small list goes first, 1.5 ms of lighting can lie beside the shadow draws. Same frame, no copies, nothing a frame old.

**How it runs.** Shadow maps are held back for 4 ms at the most; the lists come about 24 ms before the card gets to them. The small list overtakes them. Then the first of the lighting (34 known programs, by hash) goes to the queue beside, and the shadow maps to the graphics queue. What follows waits for both. **Any unknown program or list puts the engine's order back at once.** Do it like that: list what is proven, not what is forbidden.

**Three mistakes, all found by flying it with a frame written down:**

1. **It never ran beside.** The list that finishes the surfaces was marked by the engine's list, and that changes in the middle of this part. The log counter showed 0. Now the mark is the part itself.
2. **The shadows of glass and particles would have been wiped out.** The clear of that shadow texture was cut from its draws and came last. Our byte check had passed: it asked whether two groups share memory, not whether the order *inside* the result was right. `same_data.py` found it (part 6, step 5). Now clear, culling and draws stay together.
3. **At night there are more shadow maps.** Each lamp has one, without a culling program of its own, so the lists were not recognized. Now a list with nothing but draws into a depth without a stencil is a shadow map too.

After that: by day 3,117 of 3,156 frames ran beside, by night 1,999 of 2,050. In both written-down frames (11,996 and 9,639 commands) 0 reads found another writer.

**Result, 29 Dec, quick build, FSR beside the next frame in both:**

| | off | on |
|---|---|---|
| standing, by turns, two flights: frame | | -0.18 (+-0.06) and -0.23 ms (+-0.06) |
| driving, 3 laps each: fps | 34.2 | 34.6 |
| 1% low / 0.1% low | 29.1 / 26.6 | 30.0 / 28.3 |
| longest frame | 38 ms | 35 ms |
| card | 186 W | 188 W |

**The estimate was 0.6 to 1.0 ms.** It took FSR's rate (70% of what lay beside it was absorbed). Lighting and shadow draws slow each other more: draws +0.13 and +0.17 ms, compute +0.30 and +0.44. Every lap with it beat every lap without. But the processor's clock was not held in those laps (2.25 to 2.30 GHz, lower on the winning side), so repeat it before you quote it. Rain and indoors were not looked at.

## 5. Rays and generated pictures on compute queues

### Structures for rays

On by default: `LARP_PC_RAYS_BESIDE`, `_AHEAD`, `_SPLIT`, `_EARLY` (code in `structures.rs`, `rays.rs`, `submit.rs`). Four steps, 27 Dec, quick builds, by night, laps in one start:

| Step | Graphics queue waits | fps |
|---|---|---|
| Built beside, but the queue waits at the end of the batch | 1.3 to 1.5 ms | 32.0 |
| Waits only in front of the first rays (`AHEAD`) | not noted | 32.5 |
| Also: the list ends just before its first rays (`SPLIT`) | 0.6 ms | 32.9 |
| New structures that need nothing drawn start first (`EARLY`) | 0.17 ms | +0.2, within the scatter |

- **The wait was not where we thought.** We cut the list first (`SPLIT` alone): no change at all. The real wait was one of our own, at the end of the batch. Find the wait before you build the cure.
- **A real fault came out.** The engine writes over its list of instances right behind the build that reads it. The queue beside read it half written over. The graphics queue now copies the list first (0.45 MB). Look for this in every overlap: *who writes over the input afterwards?*
- **`EARLY` was first wrong, 28.2 instead of 32.8 fps:** models were built before their skinning was done, because new structures shared a list with them. Early ones have a list of their own now. `LARP_PC_RAYS_EARLY_CHECK=1` looks at inputs when recorded and three frames later.

### XeSS frame generation

- `LARP_XEFG_QUEUE` puts Intel's pictures on a high-priority compute queue; `graphics` is the old way. Standing, 9 Dec, usual renderer, one flight each: 3.7 to 2.0 ms a real frame. 18 Dec, usual renderer, 1440p output from 720 lines, by night, 3 starts each in turn, 60 s: 38.8 to 40.5 fps.
- **The simple way lost the card.** The library uses its lists on several queues, two of them its own and for drawing. A list must have the type of its queue. Only the lists that go to the queue *we* gave it may become compute lists. They are told by the place of the call in the DLL, so it works for known versions only.
- **Present thread.** The library held the engine's present for 4.9 ms a frame, in 2 of 3 frames (25 Dec trace, usual renderer). `LARP_XEFG_PRESENT_THREAD=1` with `LARP_XEFG_SMOOTH_MS=12` hands pictures over from a thread of our own. 23 Dec, 720p: 95% of the pairs within 2 ms of even, against 84 and 86%; about 1.1 fps less. In the Radeon native renderer a thread of its own always shows them (`screen_paced.rs`).
- Normal priority instead of high: 37.1 against 36.9 fps, within the scatter (27 Dec). Not measured again since the upscaler has a queue.
- Without generated pictures: 37.1 against 32.9 fps, so they cost about 3.5 ms a real frame (27 Dec, single sessions, not by turns).

## 6. Recipe: prove a change of order

Do the steps in this order. Steps 1 to 3 need the game for two minutes, then nothing. Most ideas end at step 3.

**1. Write one frame down.** Start with `LARP_PC_RENDER_SHEET=<work>/f`. When the scene is there, create an empty file `<work>/f.ask`. The next frame is written:

| File | Holds |
|---|---|
| `f-1-list.txt` | every draw, dispatch and copy: program, inputs, outputs, waits, real arguments |
| `f-1-buffers.txt` | the engine's buffers: address, size |
| `f-1-targets.txt`, `.bmp` | every texture drawn into, measured and as small pictures |

- **Ask twice, 12 s apart** (`shade-fly.ps1` does). In both our flights the first answer had only 5 commands. A good one is about 9 MB with 10,000 commands or more.
- **The first line, `RAN ...`, is the order in which lists really ran** (`c` = on the queue beside). The lines below are sorted by list number, which is another order. One of our tables was built on the wrong one and had to be made again.
- Take frames by day, by night, in rain and indoors. Ours are by day and by night only.
- The frame that is written takes hundreds of ms: do not measure in it. `LARP_PC_RENDER_SHEET_TIMES=1` also times each counted draw alone.
- These files hold data of the game. Never commit or share them.

**2. Find what could move.** Use the frame and a log of the same scene with the card's times.

| Script | Tells |
|---|---|
| `perlist.py <list> <log>` | ms of draws and compute in each list |
| `chain2.py <list> <log>` | for each stretch of compute: what it needs, who needs it, how many ms of draws lie between |
| `critical.py <list> <log>` | the longest true chain: how short the frame could be at best |
| `cut_at.py`, `why.py` | what hangs on the shadow maps, and by which surface or buffer |
| `clash3.py <from> <to>` | lists of frame N against the first lists of frame N+1 |

Traps that gave us wrong tables:
- Some inputs are named by number only (`n...`), and the list does not say whether they are written. Run `slots_written.py` first; it asks the programs themselves (needs `dxc` and your folder of translated programs). A program it cannot read counts as writing.
- `chain2.py`, `critical.py` and `clash3.py` work in steps of 4 KiB, so they show dependencies that are none. They also leave out buffers over 4 MiB, so they can **miss** real ones. Use them to find ideas, never as proof.
- Times are shared out evenly between equal jobs. Our estimates from them were too high.

**3. Byte-range collision check.** Two pieces may change places, or run together, only if no byte and no texture is written by one and touched by the other. `swap.py` holds the method, `swap2.py` the shadow case. It must include:
- arguments that the card reads from memory;
- copies, by their real buffers (`f-1-buffers.txt`; the list prints the engine's objects, not addresses);
- an address without a size: take it to the end of its buffer.

Any clash ends the idea, or needs a copy. If all is free, bound the gain before you write code: a bench off the game, or a switch that simply leaves the work out for one flight.

**4. Build it behind a live switch, off by default.** `static SET: Live = Live::new("LARP_PC_MY_SWITCH")` (`live.rs`). Whitelist the programs, fall back to the engine's order for anything else, never hold something back without a time limit, and count in the log how often it ran. Write card tests: the picture is right even if the other queue is held back as long as possible, and the test **fails** without your wait.

**5. Last-writer check.** Write a frame down with the switch **on**, then `same_data.py <f-n-list.txt>`. It goes through the frame in the engine's order and in yours, and asks of every read: did the same command write this last? The answer must be `0 reads find another writer`. This found what step 3 missed.
- The engine's order is rebuilt in that script for the shadow maps only. For your own change, rewrite the part that builds `old`.
- It leaves out ranges over 64 MiB, and it says nothing about two pieces that run at the same time. For that, check the pairs on both queues as in step 3 (`shade_check.py` does it for the shadow maps).

**6. Pictures, by turns, standing.** `live-turns.ps1 -Switch LARP_PC_MY_SWITCH -Values 0,1 -Seconds 6 -Shots`. It writes the switch into the file that `LARP_PC_LIVE=<file>` names (lines of `NAME=number`, read four times a second). Then `shots_pair.py <live log> <out.png>`: a switched pair must differ no more than two pictures of the same setting. Look at them too, at full size. Clouds, palms, cars and moving shadows always differ. A short flash can slip through.

**7. Numbers, same flight.** `turns_read.py <run> <live log>`: "frame takes", with its +- value. About 33 triples gave +-0.03 to 0.08 ms. A gain smaller than twice the +- is no gain. Look in the log for your counter: "no difference" often means that the switch never arrived.

**8. Laps, driving.** Three each in mixed order, first lap thrown away, clock held. `loop.ps1 laps` takes only switches in its own list (`$Live` in `loop.ps1`); add yours, or use `loop.ps1 ab`, as `scale-drive.ps1` and `shade-drive.ps1` do. Then a long drive of several minutes with autosaves, by day and by night, before anybody plays it.

**9. Write it down,** also if it failed: estimate, result, what was not looked at.

## 7. Safety

**Never do these. They hung or lost the card, or worse:**

| What | What happened |
|---|---|
| Task (amplification) shaders | hung this driver every time (27 Dec) |
| `ExecuteIndirect` that sets root arguments | the same. `draws_cost.rs` leaves both out unless told otherwise: do not tell it |
| Streaming AMD's hardware counters (GPUPerfAPI), begun in one list and ended in another | a time-out, then the card was lost; minutes later, in a repeat off the game, the whole PC went down (stop 0x133). Very likely the cause, not proven. Our code for it is not in this repository |
| Joining draws whose pixel data differs, without handing the data on | card lost at once |
| Reading a part of a reserved buffer that has no memory | stops this card with one read, although Direct3D promises zeros. Cured: `LARP_PC_GROUND` puts zeros there. Leave it on |
| Rays through a structure that is not built yet | reported for Radeons in Vodka Continued (issue 473, pull request 444). The guard in ours (`traces_unbuilt`) stays |
| Writing the window's buffers from another queue than the one they were made on | removes the device |
| A list of one type on a queue of another | removes the device (XeSS, part 5) |

And: no driver compiler (register or spill counts), no card test and no second Direct3D program while a game runs. One such count in the background froze the game for 300 to 520 ms again and again.

**If the card is lost** (`0x887A0005`, `0x887A0006`, `0x887A0007`):

1. Stop. Do not start the same thing again, and do not repeat it off the game "to be sure". That is how the PC went down.
2. Keep the log and the list of switches. The first error counts, not the last.
3. Wait at least 30 s between tests that may reset the card: Windows stops the PC after 5 resets in 60 s.
4. Turn off what is new, then the overlaps: `LARP_PC_SHADOWS_BESIDE`, `LARP_PC_UPSCALE_BESIDE`, `LARP_PC_RAYS_BESIDE=0`. If it still happens, use the usual renderer (`LARP_DIRECT` off).
5. Ask the person, then run once with a record. `LARP_D3D12_DRED=faults` costs next to nothing but names only a bad address; in three of our losses it found none. `LARP_D3D12_DRED=1` names the list and the commands and costs about 9 ms of processor time a frame.
6. A program can be left out by hash: `LARP_PC_RENDER_SKIP=<hash>+<hash>`. If nothing goes to the card at all, `LARP_PC_RENDER_LABELS_FILE=<file>` says which queue waits for which.
7. Read your own last change before you blame the driver, the card or its settings.

## 8. Open ideas

**All gains here are estimates or upper bounds, not results.** Ours were too high nearly every time: 0.6 to 1.0 became 0.2, 1.2 became 0.05. Halve them at least.

| Idea | At most | State |
|---|---|---|
| Leave out draws that end up hidden (last frame's depth) | 1.6 of 6.3 ms in the main pass, 0.6 of 1.1 in depth passes | From draws timed alone on 27 Dec, before calls were joined further. If draws overlap, less. Not proven in the game |
| Cheaper surfaces: fewer or lighter triangles | not known | On 27 Dec half of the main pass went by the number of triangles (a fit, 86% explained). Fewer values from mesh to pixel programs: tried, no gain and broken pictures |
| Lighting programs beside frame N+1's **depth pass only** | not known | The whole lighting clashes. The depth pass is only 0.66 ms long, a hand-over costs 0.5: likely little |
| The light cache on a queue of its own | 0.38 ms | 1.66 ms in 58 jobs, 1.28 of them need late results of their own frame. An earlier note said 4.5 ms: corrected. Needs copies of 16 inputs |
| Empty ray programs in the third stretch (probes, bounce light) | about 0.3 ms | What is left between the bound (1.2) and `LARP_PC_ASLEEP=2` (0.86). There 95 of 253 have work, and running work hides part of the cost |
| Exact waits on by default | 0.13 ms, measured standing | Needs night, rain, indoors and driving pictures |
| Compute at the frame's beginning on a compute queue | likely little | 1.38 ms could go by its needs, but these lists already lie beside FSR. Reasoned, not measured |
| XeSS queue at normal priority, now that two more queues are busy | not known | Our reasoning from the queue test in part 2. One switch, no code: `LARP_XEFG_QUEUE_PRIORITY=normal` |
| FSR's faster programs for 1440p output | not measured | At 4K they gave 3.93 to 3.53 ms with the same bits (`scripts/improve/fsr/faster.py`) |
| "Work Lists" of Direct3D 12 | not known | Made for many programs with nothing to do. Draft of August 2026, a preview is announced for 2027 |

**How far can it go?** `critical.py` on one written frame (29 Dec): 22.9 ms of draws and compute one after another. The longest true chain is 16.9 ms, or 14.6 with a copy of everything that is overwritten. This is a bound, not a plan: it assumes that work side by side costs nothing, and part 4 shows that it does. The long part is one real chain (light cache, rays, probes, volumes): each reads what the one before wrote.

**Most useful from others:** parts 3 and 4 on an RX 7000 or 9000, on NVIDIA and on Intel. The code is not tied to one maker, but which work gets along on a card is. Send "frame takes" by turns, fps, 1% low, watts, card, driver, resolution, and what you did not look at.
