# Map of the branch, and whose work it is

More than 250 commits on 1.1.3, in the order they were made. **Nobody should have to read that from top to bottom.** Take a topic, look at its files, and tell us which ones you want as pull requests of their own.

Each topic has switches, so it can be turned off and measured alone. In commit texts, V4 to V8 are our own names for states of this work, not releases; `LARP_...` are its switches.

| Topic | Look at | Begin with these commits |
|---|---|---|
| **XeSS frame generation beside the drawing** | `crates/larp-gpu/src/xefg*`; `LARP_XEFG_QUEUE`, `LARP_XEFG_PRESENT_THREAD`, `LARP_XEFG_SMOOTH_MS` | 8dd68042, 5987ded7, 2607fb56, 4c124191 |
| **Register spill, RDNA 2 defaults** | `crates/larp-shader/src/emit/bitcode/tails.rs`, `dead_old.rs`, `scripts/shader-census`, `docs/development/shader-register-pressure.md` | 0f5068cf, 69c5eb45, 14cc3b1a, 17c94465 |
| **Only what changed goes to the card** | `heapfeed.rs`, `draw.rs` in `crates/larp-gpu/src`; `LARP_OBJECT_CHANGED`, `LARP_MARKS_PAGES` | e3feb427, 12c6b8c5, 158c8e53, 6e488831 |
| **Waits, locks and wake-ups** | `crates/larp-hle/src/joinwake.rs`, `apps/larp/src/title_opt/job_own.rs`, `mips.rs` | ec9f58ee, 94977098, e0aa4d16, 460d69fc |
| **Tables and views of a draw** | `descriptor.rs`, `draw.rs` | 86839c80, beaf2ebe, 41c4fded, 8a55323e |
| **Hot spots of the game's code** | `apps/larp/src/title_opt/`; `LARP_TITLE_CUTS` (a bit each) | dfd9b313, d1d4f44b, 78cd90b1, 3ff9292f |
| **Sound** | `crates/larp-hle/src/modules/{xma_cache,dsp}*`, `title_opt/filters.rs`, `crates/larp-opus/build.rs` | dfd9b313, dc81c9f5 |
| **clang for the C parts** | `crates/larp-deflate/build.rs`, `crates/larp-opus/build.rs` | dc81c9f5 |
| **Memory and loading** | `dstorage/`, `mips.rs`, `resource*`; `LARP_TILE_QUEUE`, `LARP_INFLATE_CACHE_MB` | cee1e178, 9687a2b1, feb0dc47 |
| **Console instructions on older processors** | `crates/larp-loader/src/console_insn*` | 2b04d2af, ab5a1f18, 18e5d1d5, 93e7f98a |
| **The Radeon native renderer** | `crates/hustler-pc`, `crates/hustler-pack`, `crates/hustler-sound`; `LARP_DIRECT` | 42f8a465 (as it came), then everything after 89572d05 |
| — rays beside the drawing | `render/rays.rs`, `render/structures.rs` | 2aaea021, ae65cfa5, 7923292a |
| — joined and sorted draws | `render/runs.rs`, `render/rows.rs` | c7045c30, f64007a6, 2c12053d |
| — no memory, no read (lost card) | `render/space.rs`, `render/views.rs` | 18e32e9d, 571a783e |
| **Starting the game by itself** | `crates/larp-hle/src/modules/gameinput.rs`; `LARP_AUTO_ENTER=1` | 24519c75, 2c53c13f |
| **The improvement loop** | `scripts/improve`, `docs/improvement-loop` | the last commits |

**Three renderers, and what we call them:**

| Name | What it does | Where |
|---|---|---|
| **usual renderer** | translates the console's drawing commands; for every card | the normal program (*Normal* in the launcher) |
| **your native renderer** | draws from the engine's own data, without that translation: Hustler, by CoinTosser and contributors | `native/`, a program of its own, mostly used on RTX |
| **Radeon native renderer** | the same kind, from Hustler's AMD version by Macko, changed by us | `crates/hustler-pc`, inside the normal program, `LARP_DIRECT=1` |

The last two are relatives, not steps: neither contains the other. The switch, the folder `scripts/improve/direct` and older commits still say "direct"; that is the Radeon native renderer.

**Two copies.** `crates/hustler-pc` stands beside `native/crates/hustler-pc`. We did not merge them: ours needs this program's translator and settings, yours has its own launcher. Six fixes are brought over to `native/` already (next table); the rest can follow if it is wanted.

**Fixes in your native renderer** (`native/crates/hustler-pc/src/render`), found on an RX 6800:

| What | File | Commit |
|---|---|---|
| Coloured blocks and noise on the sea floor and other ground: what was drawn into was read before it was ready | `recorder.rs` | 931122e0 |
| Light from rays written into pictures that were laid out for reading (`LARP_PC_WRITES_LAID=0`: as it was) | `recorder.rs`, `layouts.rs` | b1eaf80d |
| Lost card: a program read where no memory lies (AMD only; `LARP_PC_GROUND=0`: as it was) | `mapper.rs`, `space.rs` | 0d09b364 |
| Answers to queries (what is hidden, the game's clocks) never arrived on AMD | `transfer.rs` | ad3c0a8c |
| "No constants" read as ones instead of zeros on AMD | `views.rs`, `records.rs` | 426715ad |
| A texture that goes away left an empty view of the wrong kind | `views.rs` | 7a6374ec |

Tested by the renderer's own tests on the card, **not in the game with `native/`**: your launcher keeps it closed on RX 6000, the only card we have. In the game the same cures run in our Radeon native renderer. What `native/` needs is a drive on an RTX, and on an RX 7000 or 9000.

## Not ours

Everything below is under GPL-3.0-or-later like this project. If your name is missing or wrong, tell us and it is corrected.

**The project itself:** Vodka Continued and its contributors; VODKA by skuzadev and contributors, and larp, which it comes from.

**The Radeon native renderer:** Hustler by CoinTosser and contributors; its AMD version by Macko (`hustler-amd`, state 6c788106f), brought in with 42f8a465.

**Open pull requests of this repository inside this branch.** They stay their authors' work and should be merged from there, not from here:

| Pull request | Author | What |
|---|---|---|
| 38, 39 | sanjxz54 | oversized vertex and index views; when descriptor heaps are given back |
| 387 | Selene0623 | switches for building ray structures, from vodka-rdna |
| 508 | NeonHeron | objects of a pool when the player is moved far |
| 550, 594, 626, 627, 654, 661 | Sinkleberg | page walk's rest, half precision, fence waits after a rewind, cube faces, idle memory named again, scratch buffers |
| 614 | SrWick.wick1902 | a draw is left out while its pipeline is made |
| 628, 645, 646 | Shorty | pipelines after memory ran out; two crashes |

**Pull requests of larpcity/larp** (the repository is no longer reachable; authors from the commits):

| Author | Numbers |
|---|---|
| Ibn-batutta (ابن بطّوطة) | 5000, 5008, 5010, 5011, 5017, 5040, 5045, 5047, 5049, 5054, 5301, 5310, 5314, 5316, 5365, 5377, 5390, 5441 |
| Dennis Bräu | 5273, 5274, 5275, 5276, 5278, 5279, 5280, 5282, 5283 |
| Nik1313132 | 5349, 5350 |
| hombx | 2089, 2274 |
| Novus | 5288 |
| disc0veryHL | 5032 |
| RanoGames | 5321 |
| Habib (HabibX34) | 5237 |
| not recorded in what we have; please tell us | 768, 1141, 1738, 3607, 4605, 4613, 5141 |

**From other projects:** asking the process itself for its threads instead of the whole PC (`crates/larp-core/src/own_threads.rs`) after mayathaim-hue (tequila 209). Loop tails and loop exit by Aintor (vodka-rdna 196 and 159). `apps/larp/src/title_opt.rs`, `priority_scan.rs`, `rt_collector.rs` and `borrowed.rs` from larp-more-better 0.8.1 and 0.9.1. Wide lighting tiles by challi1337, after fablinoo/kelvaroq.

**The shape of nine compute programs** (`scripts/improve/direct/ported/`) and the cure for lost light at Low global illumination (`shaders/replace/34fb51b8a0312e82.compute.hlsl`) are PengVIn's, by Panzanella and contributors ([PengVIn](https://git.gtahub.st/Panzanella/PengVIn), GPL-3.0-or-later). Vodka Continued 1.1.4 was brought in by thiagohille ([pull request 1](https://github.com/JonasGMorsch/Vodka-but-my-way/pull/1)), who also gave the packs for RX 7000 and 9000 the facts of their cards. Full-detail reflections (`apps/larp/src/gi_ultra.rs`) are skuzadev's; we only made them take effect here.

**Tools used, not included:** VIrage, LibreHardwareMonitor, PresentMon, Radeon GPU Analyzer, Windows Performance Toolkit, Microsoft's DirectX shader compiler.
