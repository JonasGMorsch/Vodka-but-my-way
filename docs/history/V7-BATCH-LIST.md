# V7: the big batch (begun 2026-12-27 00:15). User's order: "only build after you do them all"

One game build at the end, everything behind its own switch, so that one session (`session.py`) tells them apart. Compiling for unit tests is fine; no game build before.
Costs: trace `cs3` (425 ms a frame at 34 fps, 2.3 GHz), `title_these.py`. LMB = larp-more-better 0.9.1, `runners\lmb-091` (GPL-3.0).

| # | What | From | Cost now | State |
|---|---|---|---|---|
| 1 | Switches that turn while the game runs (`LARP_PC_LIVE`, `render/live.rs`) | own | - | DONE 93c788db |
| 2 | Structures for rays built on a queue beside the graphics queue (`LARP_PC_RAYS_BESIDE`) | own; LMB does it with the title's contexts | card 1.8-2.0 ms | DONE 0f0074ae, tests with D3D's checker clean; card time to be seen in laps |
| 3 | Texture residency job: at most 3 ms of a frame, the rest next frame | LMB `native/mips.rs` | spikes | DONE 7e0670b1; cause of the spike at the start, from trace cs3: 15-18 ms of texture jobs in single frames on the render thread |
| 4 | Textures shown for the first time paced too, unless somebody waits | LMB study | spikes | DROPPED: see 4b; the texture half is what 3 limits |
| 5 | Critical-section lock `4b40`: read before trying, PAUSE | LMB `native/hooks.rs:5010` | 1.4 ms | DROPPED by measurement: 70% is the first exchange fetching the lock's line from another core, 4% is spinning; LMB's version would save 0.06 ms |
| 6 | Worker wake and sleep `4da4240`, `221c3b9`: no needless kernel wakes | LMB `event_ticket.rs`, `thread_policy.rs` | 3.2 ms | LAST: 2.7 of 3.2 ms is Windows waking a sleeping thread (`NtSetEvent`), our workers linger already; no cheap cut found |
| 7 | Occlusion: large triangles `5283bf0`, triangle setup `4de98b0` | LMB `larp-recomp/occlusion.rs` | 1.6 ms | REOPENED (user, 12/27): measure here. B42 was an older V5-based build judged by fps alone, before today's per-function traces |
| 8 | Box against planes `4e94350`, Hi-Z test `4e3c0e0` | LMB larp-recomp | 3.5 ms | REOPENED (user, 12/27): measure here, not by LMB's defaults |
| 9 | Poses `4da5ae0`, `4da5740`; skin matrices `534dba0` (0.03: drop) | LMB larp-recomp | 3.1 ms | REOPENED (user, 12/27): measure here, not by LMB's defaults |
| 10 | Shader parameter lookup `1d7580`, `find_component` `4e8f440` | LMB larp-recomp | 1.5 ms | REOPENED (user, 12/27): measure here, not by LMB's defaults |
| 11 | The title's dearest: `96f50` (6.0 own, 12.7 all), `3261fd0`, `23e01c0`, `35a3b80`, `4d9c460` | own | 14 ms own | WAITS for the counter lap (misses by function): largest single one is 6 ms, the rest is spread; see 23 |
| 12 | Bink opens a video: one thread full for 440 ms | trace `ddh`, 14.3 s | 440 ms once | LAST: one thread for 440 ms when a video opens, no frame waits for it |
| 13 | Sound command ring 8 slots, not 2: a frame does not wait for the mixer | LMB `audio_cmd_ring` | waits | LAST: no such fault in 1,821 logs; no speed in it |
| 14 | Water disturber order (ripples and foam flicker) | LMB `larp-hle/water_order.rs` | picture | LAST: no such fault in 1,821 logs; no speed in it |
| 15 | Reflections flicker: bounded paint views; our glass shader 36f04a4e | LMB `probes.rs`; own | picture | NEEDS THE GAME: look at the glass table with the new build |
| 16 | Guards against hangs: `2626830`, `2626930`, `ad5100`, `c32580` | LMB vehlock/poolfull | - | LAST: no such fault in 1,821 logs; no speed in it |
| 17 | Character network: 184 dispatches to 2 (`d3ac60`) | LMB `char_graph.rs` | card | DROPPED for direct drawing: LMB's is built on the old renderer; the 356 tiny dispatches are another program (`e30970f1727063fd`, culls up to 32 things a call) |
| 18 | The title's own async passes beside eight recorders (lending) | LMB `async_lend.rs`, `async_order_ring.rs` | card: gaps 5-7 ms | NEEDS THE GAME: only if five recorders (`ddk5`) show a gain |
| 19 | DirectStorage with unpacking on the card | LMB `pc_dstorage` | unpacking 300 ms in 4 minutes of all threads; reading 2.2 s | measure first: next to nothing to win here, 65 GB more disk |
| 20 | TLS thunks | LMB `tls.rs` | under 0.02% of samples by name | dropped by measurement |
| 21 | Recorder: only what changed for a draw is worked out again | own; `Recorder::arguments` 48 of the 105 ms our renderer takes | 48 ms | DONE; off the game 1690 -> 1220 ns a dispatch (`recbench.sh`) |
| 22 | New textures cost less (nothing over nothing, format table, sizes kept) | own | part of 3 | DONE 7e0670b1 |
| 23 | The title's single hot spots: shared counter one by one `51e6995` (0.33), 16 KB cleared at each call `89de0c` (0.5), bits by index `a5a6a` (0.7), pointer chain `1d759d` (0.6), `4da3423` (0.43), `3e588c9` (0.44) | own, `title_hot.py`, `title_spots.py` | 3 ms | open |
| 24 | Lighter waits: behind copies, between writers and readers, at the ends of lists | own; 830 barriers a frame in the log of v7-hunt-20261226-233402 | 0.7 ms of the card (from counts x bench) | DONE, tested by contents; laps to confirm |
| 25 | One listing of a frame with the new `WAIT` notes: are there waits between the 356 dispatches of `e30970f1727063fd`, and which are needless | own | open | needs the build |
| - | Holding back waits between calls that write nothing | own | - | DROPPED: 260-390 dispatches a frame write through the heap without their plan saying so |
| 26 | A view for one draw is made once a list | own; 2,500 a frame, 7 of 10 said before in their list | of 4.9 + 2.7 ms | DONE 4018466e, tests with exact values |
| 4b | Pace buffer bursts | - | - | DROPPED: flat in the spike of cs3 (`hook_bursts.py`); only the texture jobs swell |
| - | Empty mesh draws left out, or drawn without `ExecuteIndirect` | own | - | DROPPED AGAIN: 2,224 draws' counts (1,638 empty) lie in one block the card fills; the processor cannot know them when it records. Do not turn `LARP_MESH_RECORDS` on |

**How 7-10 are judged (12/27):** (1) each function against the title's own code off the game: same results, ns a call on this Xeon; (2) those that win go in with the title's code still reachable and a live switch, so
that one game start flies both ways; (3) a trace of both: ms a frame of that function, CPU ms, CPU W, busiest thread. Kept if the function itself gets cheaper and nothing else gets dearer, even below what fps can show.

## State 2026-12-27 03:15 (append only: this replaces the states above)

| # | State now |
|---|---|
| 7, 8, 9, 10 | MEASURED with 20,000 real calls each: only `1d7580` is quicker (314 -> 177 ns), in V7 as f5a106c5. `5283bf0` +1%, `4e3c0e0` +3%, `4de98b0` +7%, `4e8f440` +7%: dropped. `4e94350`, `4da5ae0`, `4da5740`: not taken |
| 11 | `96f50` runs at 1.4 instructions a cycle with 0.1 misses: nothing big in it |
| 18 | `ddk5` (five recorders, the title's async) 29.4 against 35.5 fps: only lending would do, a big port. The card is not what the next frame waits for |
| 27 | NEW, DONE: the frames' data, only new bytes (e9c388bf). +0.9 fps, -19 ms CPU |
| 28 | NEW, DONE: buffers written again, only new bytes (74e16810). +0.45 fps, 1% +1.1 |
| 29 | NEW, DONE: sums of the title's own textures by marks (cfb42066) |
| 30 | CLOSED: the small copies are not needless; fewer barriers win 2-5% of 2.5 ms: dropped |
| 31 | CLOSED: the writable views there are real; it stays |
| 32 | NEW, DONE: each view made once, sizes of textures remembered (b215ac5b), about -3 ms CPU |
| 33 | NEW, OPEN, the largest: `Recorder::arguments` 36 ms a frame in the full build; bench first (`recbench.sh`) |

## State 2026-12-27 05:50 (append only)

| # | State now |
|---|---|
| 34 | NEW, DONE (quick build): neighbouring mesh draws in one call (954c1e48 and after). +0.4 fps at 4K, -0.6 ms card. Needs pack\v7\v7k.runs and v7k.reads, `LARP_PC_RUNS_FILE` |
| 35 | NEW, OPEN: the pixel program's constants in the row too; bench first |
| 36 | NEW, OPEN, small: split `3d83310` (0.35 ms of the main thread's wait at 1440p, nothing at 4K); shared tree, race risk |
| 37 | OPEN: ray split `LARP_PC_RAYS_SPLIT` (1.3 ms of waiting at 4K, the largest gap left); find out what lost the device first |
