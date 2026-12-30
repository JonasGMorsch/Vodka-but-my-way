# The card: what is wrong, and the plan (12/26, 18:50)

Written after reading AMD's guides, the tools' manuals and our own measurements. Every number says where it comes from. "Guess" means guess.

## 1. Where we stand

| | Now | Goal | Source |
|---|---|---|---|
| Real frame, direct drawing | 27.2 ms (36.8 fps) | 25 ms (40 fps) | sweep cs4, 3 laps |
| The 3D queue works | 28.6 of 29.6 ms, traced | | `cs3`, `card_frame.py` |
| Power | 120 W of 200 | higher at the same clock = units used | cs4 |
| Other compute queues, second copy queue | 0% | | Windows' counters while playing |

**So: the queue is full, the units are not.** 2.2 ms a frame have to go, or be done beside something else.

What the 3D queue does in 23.9 ms (timed lap 08bea3ef, night, 720p):

| ms | What |
|---|---|
| 4.7 | drawing the G-buffer |
| 3.9 | about 1,100 kinds of work too small to be listed |
| 2.0 | structures for rays |
| 1.8 / 1.1 | other drawing / shadow maps |
| 1.5 + 1.5 + 1.4 | rays and reflections, light cache, screen probes |
| 1.1 / 0.9 / 0.9 / 0.7 | lights and materials / culling / clouds and fog / picture |
| 2.1 | ours: "lists of our own" 0.8, copies 0.4, layouts between lists 0.3, clears 0.3, rest |

## 2. What is known about the causes

1. **Waits.** ~1,000 barrier calls a real frame (cs4-7). One costs 8 to 9 us behind large work and 3.9 behind small work as we did it, 2.0 done lightly (`what_waits_cost`). AMD: barriers can drain the card, keep them few, put them together.
2. **One queue.** AMD names shadows, depth and picture effects as partners for async compute, and says the top level for rays belongs on the compute queue if possible. NVIDIA: structures on async compute hide "almost completely". All of ours is on the 3D queue.
3. **Work done more often than needed.** A real frame builds **4.1 top levels** (6,060 instances in all), 13 structures, brings 8 up to date, makes 2.7 smaller and unpacks 100 buffers (cs4-7).
4. **Registers: better than thought.** 90 costliest compute programs through AMD's compiler for this card (`victory-cache\rga\direct-20261226.txt`): of the 67 it could read (5.0 of 8.6 ms) **none spills**; 0.3 ms run with over 128 registers; 1.95 ms use over 1.4 times the console's. 23 it could not read, the heaviest among them (light cache 0.77, Gather_Classified 0.41 and 0.25, RaytracingResolve x40). The earlier work paid; what is left here is those 23, the pixel programs (never checked), and the 52 ray programs the pack leaves out.
5. **Memory of the card.** AMD advises about 80%: 12.2 of 15.2 GB. We are at 12.3 to 13.6 at 1440p; 4K needs more.

**Not known, and everything above depends on it:** which of these really holds the units back. Nobody has measured how many waves are in flight, pass by pass.

## 3. The plan

**Step 0. The picture first.** Blocks at 4K (`hunt_order.txt`). No speed work counts on a broken picture.

**Step 1. Measure what limits the units (one session, no download).**
- PIX is installed. `pixtool launch ... take-capture --open save-high-frequency-counters` gives the waves in flight and what limits them as a table; a saved frame can be played again off the game, with a changed shader or without a wait, as often as wanted.
- Risk: on the older path a capture needed over 64 GB of RAM (12/11). Direct drawing was never tried. Second way: AMD's counter library lies in PIX's folder (GPUPerfAPIDX12); our renderer can ask it itself around each pass. Third way: AMD's panel for the command line (a download; the owner had those tools deleted on 12/11: ask first).
- It decides the order below: mostly held by waits -> step 2 and 3 first; by registers -> step 5; by memory -> step 6.

**Step 2. What is written already, one lap each way.**
| Switch | Expected |
|---|---|
| Lighter waits (`LARP_PC_WAIT_PROGRAMS`) | 1 to 2 ms, from the bench |
| The title's async compute (`LARP_SUBRENDER_WORKERS=5`) | +0.7 fps from the queue on the older path, against what five recorders cost |
| Finer textures spread over frames (`LARP_PC_FINER_MIB`) | the skip at the start of movement |

**Step 3. Structures for rays: 2.0 ms.**
- a. Why four top levels? Two for the same instances = one too many. Off the game first: compare their instance lists (`listing::rays` writes them down).
- b. What stays goes to a compute queue beside the G-buffer; the first pass that traces waits for it. Best case: nearly all of it hidden.

**Step 4. The small work: 3.9 ms in 1,100 kinds.** With step 1's table: where several small jobs in a row each wait though none reads the other's result, one wait for all. `CS_RaytracingResolve` (40 a frame), `CS_BatchCullInitArgs` (44), `CS_InitBatchCullDispatchArgs` (32) first. Proof off the game: the same frame played again, same picture.

**Step 5. Registers.** The 23 programs AMD's compiler did not read (why not?), all pixel programs over 0.05 ms, then the 52 ray programs.

**Step 6. The G-buffer: 4.7 ms, the largest single part, never looked at.** With step 1's table: triangles or pixels? Then culling, or the programs, or how the targets are packed.

**Step 7. Memory** (user, 12/26: the build before used far less, and that would help PCs with a 12 GB card). Same laps of cs4, the driver's own figure at the end, 720p to 1440p:

| | On the card |
|---|---|
| Play build v7tq (translator) | **10.0 GB** |
| Direct drawing before today's reserve | 11.4 GB |
| Direct drawing now | 12.5 GB |

Where the 2.5 GB are: **memory for geometry and buffers** 4.5 GB in direct drawing, about 3.2 in the play build (geometry 1.6, copies 1.2, rest 0.3); **streamed textures** 3.1 against 1.6. Drawing targets (2.0) and ray tracing (1.1 to 1.2) are the same.
- a. Geometry: the reserve of 512 MB can shrink once the drive runs; memory is put behind everything the engine takes, also what never reaches the card: count that first.
- b. Streamed textures: **1.8 of the 3.1 GB are shown by nobody** (32,254 textures at the end of cs4-7), kept so that they need not be read again. Shown are ~1.3 GB, less than in the play build. A switch is there: `LARP_PC_RENDER_KEPT_MIB=<n>`, `LARP_PC_RENDER_KEPT_SECONDS=<n>`. One lap with 512: what do more reads cost? Then set it by the card's size.
- c. **By the card's size, 8 to 24 GB: written 12/26 19:20** (`render/by_card.rs`, `LARP_PC_BY_CARD=0` = before; 22 tests that need no card pass; NOT driven, not committed). What is only there to save work, in MB, straight lines between:

| Card | Unused textures kept | Reserve behind the pool | Targets ready | Together | Before |
|---|---|---|---|---|---|
| 8 GB | 256 | 128 | 48 | **0.4 GB** | ~1.6 |
| 12 GB | 512 | 256 | 96 | **0.8 GB** | ~2.1 |
| 16 GB | 1536 | 512 | 160 | **2.2 GB** | ~2.5 |
| 24 GB | 5120 | 1024 | 256 | **6.3 GB** | ~3.5 |

  Large cards keep more, so that less is read and unpacked again. Tequila does the same for unused textures in three steps (256 / 768 / 1536).
- d. **Not enough yet for 12 GB at 1440p:** 12.5 GB less 2.3 of extras plus 0.8 is about 11. The rest has to come from a. (geometry, 1.3 GB over the play build) and from what the engine itself aims to have streamed in (`stream_budget`; Fidelity: a third of the card on 10 GB and less).
- e. The PC's own memory: the play build holds 7.1 GB after an hour (10.6 at the most, 12/26), 2 GB of it may be unpacked files (`LARP_INFLATE_CACHE_MB=2048`). Direct drawing does not use that cache. Yesterday's long session was v7ur with the same settings; its log has only the whole PC's memory, so the 6 GB the owner saw cannot be checked. Log the game's own from now on.

## 4. Rules
- One change, one switch, one number. Off the game first wherever it can be.
- Each step ends with the same three questions: did the units get busier (watts, waves), did the frame get shorter, is the picture the same?
- A step that gives under half of what it promised is read in the counters before the next begins.
- What would add up if all of it held: step 2 about 1 to 2 ms, step 3 up to 2.0, step 4 unknown. The goal needs 2.2. So it is within reach, but not certain.

## 5. Sources
AMD, RDNA Performance Guide: https://gpuopen.com/learn/rdna-performance-guide/ - AMD, async queues: https://gpuopen.com/learn/concurrent-execution-asynchronous-queues/ (2016, older cards) - NVIDIA, ray tracing: https://developer.nvidia.com/blog/rtx-best-practices/ - AMD's counters: https://gpuopen.com/manuals/gpu_performance_api_manual/counters/ - PIX on the RX 6000: https://devblogs.microsoft.com/pix/pix-2101-27/ - AMD's panel for the command line: https://gpuopen.com/manuals/rdp_manual/radeon_developer_panel_cli/

## 6. The queues one by one (12/26, 19:45)

| Queue | Can it help? | What is known |
|---|---|---|
| Compute 1, Compute 3 | **Yes, the best chance** | Direct drawing already makes a queue of the card's for each of the engine's five: one for drawing, **four for compute, all four empty** (`submit.rs`), because our eight recording threads turn the title's async compute off. Waits between queues are built in (`Signals`). |
| Copy, second copy | A little | Textures and mappings go there already. On the 3D queue are still 0.44 ms of copies a frame. |
| High priority 3D / compute | Perhaps not reachable | **Corrected 20:00:** XeSS does not use it. Its queue has the priority "high" of Direct3D and runs on Compute 0 (counters: 25%), the two high-priority engines stay at 0 (user's picture, both builds). Direct3D's highest priority, "global realtime", needs a privilege of Windows, and one report says that AMD's driver refuses it all the same. To try once off the game: does this card give such a queue? |
| True Audio 0 and 1 | No | It does convolution and FFT. Our sound costs 16.7 ms of CPU a real frame (`cs3`): 10.8 decoding Opus, **3.1 convolution and FFT**, 1.5 the title's filters, 1.3 the rest. So 3.1 of ~390 ms at the most (0.8%), less what it costs to send it there and back, and later sound. AMD's library is of 2016 to 2019; nothing found on how the RX 6000 treats it. |
| Video codec, JPEG, decode | No | Only their own formats. |
| Timer, Security | No | The driver's own. |

**Structures for rays on a compute queue, how (step 3b):** `Recorder::finish` is one closed block (unpack, build, sizes), so it can be a list of its own. It reads meshes that the drawing queue has just skinned: the compute queue waits for that point, and the drawing queue waits for the structures before the first pass that traces. That costs two hand-overs more a frame. **What it gives depends on how much work lies between the two points**, which no log says. The frame's list from the first run (`LARP_PC_RENDER_SHEET`) does: read it before writing any code.

**More of the card's memory instead of the PC's** (user: "if we have vram, lets use as much we reasonably can"): from 16 GB on the direct renderer may keep more unpacked textures on the card in place of reading them again (`by_card.rs`: 1.5 GB on 16, 5 GB on 24). Raise the 16 GB number once geometry has given back its 1.3 GB.

### Small gains, listed so that none is lost (user: "small gains are gains")
| ms a frame now | What | Idea |
|---|---|---|
| 0.78 | "lists of our own" = the FSR upscaler | its own programs; nothing found yet |
| 0.44 | copies on the 3D queue, ~22 a frame | **written 20:00:** a copy between two textures asks for no full wait beside the texture's own (`Tracker::copied`; tests on the card not run). Then: which of the 22 are made again and again with the same content? |
| 0.29 | layouts between lists, 68 times | a texture that the next list uses the same way need not go home first |
| 0.29 | clears, 38 a frame, 8 us each | AMD: full clears to 0 or 1 are about 100 times faster than others: which of the 38 are not? |
| ? | 32 to 44 tiny jobs that prepare culling | one wait for all of a row |

Structures for rays on a queue of their own count for more where more rays are traced: the owner plays with little ray tracing because of its cost. Measure it at a higher setting too.

## Step 5, result (12/26, 22:20)

Registers are done as far as they pay: 0.21 ms of 23.9 a frame, from three programs (`v7i.pack`). 22 more programs got more waves and no time: they wait for memory.
The rest of the card's time is elsewhere: the G-buffer's draws 3.2 ms, structures for rays 1.8, gaps between work about 4. Those come next (steps 2 and 3, and structures on a compute queue).
