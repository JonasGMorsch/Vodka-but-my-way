# Every V7 fix and where it stands (12/26)

Rule (user): fixes are ported across the bases, never lost. A new base or a new way of drawing gets a column here before it is called better.

**V7 on Vodka 0.9.2, drawing through the translator (`v7/092`, exe v792): all 133 commits are in.** Checked line by line: of 28,632 lines V7 added over 0.9.1, 28,628 are in 0.9.2's source as they were; the other 4 are lines 0.9.2 rewrote itself (removal report, light bar). 0.9.2 changed none of the hand-written shaders, so `bin\shader-replace-v7` stays right.

**Direct drawing (`LARP_DIRECT=1`), first count (11:30):** 24 active, 7 through the shader pack, 18 missing, 4 to check, 62 belong to the translator (nothing to run), 18 tools. "Active" is by code path and the log of run 755e4414, not each one measured there.

## State 12/26 13:40 (commit a32ab43f): everything the play build uses is in direct drawing; driven (34.4 real fps, play build 37 to 38.5)

Ported since the first list: store of unpacked data, 96 hand-written shaders and the screen effects' settings, counters panel, XeSS on a compute queue with our beat, FSR 3.1, GI/denoiser/reflection patches, lingering memory, frame memory blocks, only changed bytes of the frames' data, large heaps in 2 MiB pages.

Found on the way and changed in direct drawing itself:
- crash recording was ON through `LARP_D3D12_DRED=0` (its presence counted): about 16 ms of CPU a frame in all direct laps so far (ddB-ddE);
- memory for both processors and for ray tracing is made ahead (waits of up to 90 ms on drawing threads);
- Intel's frame generation starts up with the menu (340 ms stood in the world's first frame);
- 26 textures a frame (8 MB, 1.1 ms of the card) went back to the processor by a guess ("plain rows"); now only those it asks for.

Open: copying a finished ray-tracing structure in place of building it again (off in the play build too). Of 4 tests that failed in Hustler's untouched source as well, two were real faults on Radeon and are fixed (occlusion answers, "no constants" read as 1: 4fc86083); the other two are a shader file and a rounding.

## All commits
| commit | what | direct drawing | why |
|---|---|---|---|
| b4bfdd9f | feat(gpu): pin FSR upscaler provider with LARP_FSR_VERSION (PR 3607) | **ported 12/26** | FSR 3.1.6 chosen on RX 6000 (cca20fa6) |
| 749a4fb5 | perf(gpu): prefer FSR 3.1 provider on RDNA 2 (0.94 vs 2.24 ms at 1440p) | **ported 12/26** | FSR 3.1.6 chosen on RX 6000 (cca20fa6) |
| 0a399f05 | fix(gpu): mark FSR upscale dispatch in card zones | **MISSING** | their own FSR/XeSS path; our pacing (12 ms), present thread, FSR 3.1 for RDNA 2 not used |
| ff8d7051 | V4 input: LARP_AUTO_ENTER=1 presses pad A 2 s after the startup queue drains and after the render phases are built (test | tool | tool, test or count |
| a98b5341 | V5 input: LARP_AUTO_ENTER statics (startup drained / render phases built) and runtime-only key | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 6dc3b5fd | perf(gpu): stripped DoF composite replacement; enable DoF pair on AMD | active through the pack | through the pack made by our translator (from 12/26 11:40) |
| 1a2f7d42 | feat(shader): cut register spill of translated compute on Radeon | active through the pack | through the pack made by our translator (from 12/26 11:40) |
| 2436f342 | docs(shader): offline register census with the installed driver | tool | tool, test or count |
| 6b725eaf | feat(shader): drop dead old values of guarded writes (LARP_DEAD_OLD) | active through the pack | through the pack made by our translator (from 12/26 11:40) |
| b3751309 | test(shader): LARP_CSE_LOCAL keeps handles and/or lane booleans block-local | tool | tool, test or count |
| 06553ca7 | test(shader): LARP_CSE_LOCAL=<kind>@<hash>,.. scopes the switch to programs | tool | tool, test or count |
| 796bf2a8 | perf(shader): enable dead-old on three RDNA 2 programs after 64-heaviest sweep | active through the pack | through the pack made by our translator (from 12/26 11:40) |
| ab5e6b5b | fix(shader): address PR #4113 review: data header, pins, dead-old tests, RDNA 2 tails default | tool | tool, test or count |
| 1561ea3e | perf(shader): default LARP_CSE_LOCAL=bools on RDNA 2 after settling the 5a51 verify question | active through the pack | through the pack made by our translator (from 12/26 11:40) |
| 8dd0c609 | perf(shader): port PR 1738 URem sink/fsub FMA and PR 1141 arcp | active through the pack | through the pack made by our translator (from 12/26 11:40) |
| b083ab17 | test(shader): stack PR 4605 RDNA2 per-lane descriptor defaults + PR 4613 Wave32 LanePairs (without 4626) | tool | tool, test or count |
| 8c473393 | feat(gpu): run XeSS frame generation's interpolation on a compute queue of its own | **ported 12/26** | Intel's pictures between are made on a compute queue (2ef3293c); not yet seen in a drive |
| 708ded6e | fix(gpu): address PR #4114 review: gate queue on XeFG, keep graphics default, order graphics after interpolation | **ported 12/26** | Intel's pictures between are made on a compute queue (2ef3293c); not yet seen in a drive |
| eb84eb92 | fix(gpu): keep XeFG own queue asynchronous; order graphics only at next present copy | **ported 12/26** | Intel's pictures between are made on a compute queue (2ef3293c); not yet seen in a drive |
| c84d2281 | perf(gpu): port V5 ec8f5b69 (table SRV no-work steady views, sampler table filter, release diagnostics counters) | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 9b193b34 | test(gpu): port V5 residency priority tiers + bounded paging waits (aeedde93) onto v0.9 (cardmem floor adapted, texevent | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 086f5f10 | perf(gpu): rc4 fast-drive fixes: scope fed snapshot source barrier off shader sync; no default RDNA2 RT batch cap | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 9b83ec89 | perf(loader): patch monitorx/mwaitx in place on hosts without them (LARP_PATCH_WAITS) | active | loader: same code runs (log: clzero, waits, insertq, 2 MiB pages) |
| 9ca6fdd9 | perf(loader): run insertq natively where it first faults (LARP_PATCH_INSERTQ) | active | loader: same code runs (log: clzero, waits, insertq, 2 MiB pages) |
| e8919db9 | perf(gpu,loader): drop source barrier on read-only fed snapshots (keep slab release); trace prelude work by kind; report | **active (loader part)** | barrier part belongs to the translator |
| 24ce9446 | diag(gpu): count fed CBV snapshot batches/copies/bytes/reuse per frame; temp LARP_FED_SNAP_BARRIERS switch | tool | tool, test or count |
| 5d9101ca | perf(gpu): send fed frame-heap CBV snapshot copies on the copy queue where it runs in parallel (gated by copy_queue_para | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 873865ab | perf(gpu): gather fed CBV snapshots with one compute dispatch per slab/source group; zero fresh snapshot slabs once (no  | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 309632aa | perf(loader): native SSE4a extrq thunk; patch insertq/extrq sites crossing 16-byte spans under thread suspension; log fi | active | loader: same code runs (log: clzero, waits, insertq, 2 MiB pages) |
| 44e6a744 | perf(loader): load-time native thunks for pointer-register clzero zeroing loops (mov rax,P; add P,40; clzero; cmp P,L; j | active | loader: same code runs (log: clzero, waits, insertq, 2 MiB pages) |
| 58a26741 | fix(loader): never pick RSP as the clzero pointer-thunk scratch register | active | loader: same code runs (log: clzero, waits, insertq, 2 MiB pages) |
| a2364641 | fix(loader): find pointer-register clzero loops (mov rax,P is Mov_rm64_r64 in iced) + test with title encodings | tool | tool, test or count |
| d5c0cc5b | perf(gpu): raise fed-heap gap bridge budget to 8 MiB and add submit/feed profiling | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| bcbe6548 | perf(gpu): raise fed-heap gap bridge budget default to 32 MiB | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 4cee3be6 | perf(gpu): parallel fed-heap staging and open-use object uploads; lock-free global-table bind gate | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 718b1162 | Optimize descriptor prefetch, pieces free-run index, RT defaults and zlib working set (rc4 build 20) | **ported 12/26** | libdeflate was the direct reader's own unpacker already; V7's store of unpacked data is behind its reader (system/store.rs, 25 GB read in place). A cache in RAM would lose there: measured, V7-DIRECT-IDEAS.md |
| 878900e8 | v6 b24: async drain-mirror remake + object upload join overlap, 4-part prepared sends, 4GiB zlib cache | **ported 12/26** | libdeflate was the direct reader's own unpacker already; V7's store of unpacked data is behind its reader (system/store.rs, 25 GB read in place). A cache in RAM would lose there: measured, V7-DIRECT-IDEAS.md |
| 87c69412 | v6 b26: port perf PRs #5017 #5282 #5441 #5316 #5280 #5045 #5390 #5276 | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| c24d2931 | v6 b27: port perf PRs #5278 #5275 #5273 #5040 #5054 #5301 #5288 | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 6acb9941 | v6 b28: port compact heap sort + dstorage PRs #5011 #5010 #5008 #5032 #5141 | **ported 12/26** | libdeflate was the direct reader's own unpacker already; V7's store of unpacked data is behind its reader (system/store.rs, 25 GB read in place). A cache in RAM would lose there: measured, V7-DIRECT-IDEAS.md |
| 228adde5 | v6 b29: port perf/fix PRs #5349 #5350 #5365 #5377 #5283 #5279 #5321 #5237 #5000 #5310 #5314 #5047 #5049 #2089 #2274 #527 | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 6370bdbd | v6 b31: index wide barrier texture identities (LarpCity #768) | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 863015b9 | v6 b31: LARP_OBJ_EARLY opt-in starts buffer-object uploads before early phase | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 0421ede5 | v6 b37: opt-in LARP_OBJ_DEDUP_UPLOADS dedups superseded texture object uploads | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 2d0b9800 | v6 b38: opt-in LARP_HEAP_EARLY_IDLE sends queued fed-heap copies while no flight is live | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| bc8c2c6b | v6 b39: opt-in LARP_OWNED_EARLY sends conflict-free owned upload prefix ahead of next submission | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| a14544c5 | v6 b40: opt-in LARP_OWNED_EARLY scans all conflict-free shadows (per-shadow blocked set) with 1 MiB retry throttle | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 60638984 | v6 b41: port larp-more-better v0.8.1 title_opt guest CPU hooks + LARP_FAST_HEAP_TABLES | active | title code: same patches run (log: title cuts, CAS->lock add, tan, scan, caches, lighting split) |
| f86421b4 | perf(gpu): no snapshot payload list when the fed-snapshot dispatch is off | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| b6077705 | perf(gpu): even XeSS frame generation, present call on its own thread; fix lost staged writes | **ported 12/26** | the steady beat is shared code now (larp-core beat.rs), held in render/screen_paced.rs |
| ea5b70d3 | dstorage: let the decoded zlib cache use a budget over 4 GiB | **ported 12/26** | libdeflate was the direct reader's own unpacker already; V7's store of unpacked data is behind its reader (system/store.rs, 25 GB read in place). A cache in RAM would lose there: measured, V7-DIRECT-IDEAS.md |
| cfcda2a2 | loader: title image and our heap on 2 MiB pages (opt-in); pieces: find room without walking every free run | active | loader: same code runs (log: clzero, waits, insertq, 2 MiB pages) |
| 26853633 | loader: large code pages after the whole-section patches; log the title's reservations | tool | tool, test or count |
| 89fda13e | Cut repeated CPU work: title hot spots, XMA frames, reverb, unzipped blocks | active | loader: same code runs (log: clzero, waits, insertq, 2 MiB pages) |
| 9156f417 | title cuts: work out a spot light's reach at a cell's seven points at once | active | title code: same patches run (log: title cuts, CAS->lock add, tan, scan, caches, lighting split) |
| 8046ef0b | title cuts: look for a point's triangle eight at a time in larger meshes | active | title code: same patches run (log: title cuts, CAS->lock add, tan, scan, caches, lighting split) |
| 118eab8c | title cuts: hold each triangle against eight points at once | active | title code: same patches run (log: title cuts, CAS->lock add, tan, scan, caches, lighting split) |
| 9ebafbf3 | title cuts: eight bones at once for skins, lists joined by their keys | active | title code: same patches run (log: title cuts, CAS->lock add, tan, scan, caches, lighting split) |
| 2cc9a097 | title cuts: tables walked sixteen places at once, faces of eight triangles | active | title code: same patches run (log: title cuts, CAS->lock add, tan, scan, caches, lighting split) |
| 0bb569a6 | Bind: read, hash and check descriptor tables in larger steps | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 03a041e3 | Measure frame delay, wake job workers at joins, drop the table store | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 2145c7e4 | Build the C decoders with clang-cl, filter sound eight samples at a time | **ported 12/26** | libdeflate was the direct reader's own unpacker already; V7's store of unpacked data is behind its reader (system/store.rs, 25 GB read in place). A cache in RAM would lose there: measured, V7-DIRECT-IDEAS.md |
| 58b43949 | Translate a long title list on several threads; larger state caches | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 8baec5b2 | Submit ahead and large title heaps by default | **ported 12/26** | the game's large heaps in 2 MiB pages (569ca730) |
| f2000760 | The title image's data in 2 MiB pages by default | active | loader: same code runs (log: clzero, waits, insertq, 2 MiB pages) |
| 0da84f0e | RDNA 2: one more compute program with fewer registers | active through the pack | through the pack made by our translator (from 12/26 11:40) |
| 8e1d4ea5 | Fed heap: send only what the title wrote and the card lacks | **ported 12/26** | render/cached.rs sends only changed runs (cca20fa6) |
| 19faee25 | Fed heap: the two upload cuts are on by default | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 02b129b3 | Buffer objects: a close sends only what changed (LARP_OBJECT_CHANGED=1) | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 349a2652 | Uploads: 64-bit marks by AES instructions instead of copies of what was sent | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 23e8c1bb | Buffer objects: send only what changed, by default | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| ad6c8ea4 | Taken buffers' twins (LARP_TAKEN_TWIN), XeFG without its copy of the picture (LARP_XEFG_KEEP_PICTURE) | **MISSING** | their own FSR/XeSS path; our pacing (12 ms), present thread, FSR 3.1 for RDNA 2 not used |
| 8c7b6eb0 | Twins and two lighting profiles on by default; XeFG switches to measure its cost | **MISSING** | their own FSR/XeSS path; our pacing (12 ms), present thread, FSR 3.1 for RDNA 2 not used |
| 9a1adbcf | Fed snapshots: clear only what a slab's slots reach; LARP_TWIN_LOG | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| c3d02f76 | Time depth twins one by one; optional skip of an unchanged stencil copy | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| fab06a1b | Trims behind switches: quiet forgetting, slim shape list, cache asked first, late mip releases | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| bee6cf24 | Three switches, off by default: four-page marks, submit help, mapped object blocks | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| a71b9ed6 | Compare the title's frame-heap write-backs 16 pages at a time too (LARP_MARKS_PAGES=1) | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 2fdb23e9 | Slim shape list, quiet forgetting and four-page marks on by default | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 738c114c | Writers in card memory wait only for writers of the same bytes | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 2e8cb0e4 | Rewrites of different global tables beside each other (LARP_GLOBAL_TABLES_APART=1) | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 95a19ebc | Mip reads: count a landed piece under its buffer's lock (LARP_MIPS_LAND_APART=1) | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| d0ab5baa | Mip reads: look for the handles' lock a while before sleeping (LARP_MIPS_SPIN_US) | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 305b9ec2 | Tables apart, mip pieces apart and a short look for the handles' lock by default | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 73c715fc | Test the one-at-a-time table gate by name, now that it is not the default | tool | tool, test or count |
| 698c9c2b | Storage workers may look for the lanes before sleeping (LARP_DSTORAGE_SPIN_US) | **not needed** | its readers sleep on their own queue; 22 ms/s asleep in reads in trace ddE |
| fc294f53 | Title job workers: a longer look before sleeping, and how wide jobs spread (LARP_JOB_LOOK_US, LARP_JOB_SHARE) | active | title code: same patches run (log: title cuts, CAS->lock add, tan, scan, caches, lighting split) |
| 63d8b37b | Every lock can look a while before it sleeps (LARP_LOCK_SPIN_US) | **active (V7 code only)** | the renderer uses std locks; off by default in V7 |
| ce4982ff | Cargo.lock: larp-gpu uses larp-core | tool | tool, test or count |
| 5a5180e1 | Buffer views: padded ones from the fed copy, asked again after a cut, 12-byte ones near a copy's start | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 9282dbcd | Locks look 30 us by default; title queues' turns waited for asleep; the job look keeps to its queue | active | title code: same patches run (log: title cuts, CAS->lock add, tan, scan, caches, lighting split) |
| 5c6caffd | Upload heaps made ready at the menu and kept (LARP_UPLOAD_READY_MB, off) | **ported 12/26** | principle: the shared heap's pieces and ray-tracing memory are made ahead by threads (c2a0b2f3) |
| f836fcca | 512 MB of upload heaps ready at the menu by default | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 8e8721ee | Upload spares' test follows the number kept ready | tool | tool, test or count |
| 9ebf3d88 | 1 GB of upload heaps ready, less where little memory is free | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 0fa575a5 | Count how many of the title's table fills repeat (LARP_TABLE_REPEATS=1) | tool | tool, test or count |
| 8d1c9574 | Views of placed buffers of a known kind: found by their fields, not worked out anew | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| a47757f9 | Views a list showed before are answered in the caller, before the large functions | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 841fcfaa | LARP_TABLE_REPEATS: also without the data of single draws | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 0d92cc1a | Title cuts: a key's place, spheres near a point, a table emptied (LARP_TITLE_CUTS 0x40000, 0x80000, 0x100000) | active | title code: same patches run (log: title cuts, CAS->lock add, tan, scan, caches, lighting split) |
| ca1af927 | LARP_CARD_TIMES: how draws' stages are found in the cache of promoted arguments, and what empties it | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| b3cc25c4 | Tables the title filled for a draw are read without the counts of the layer's writes (LARP_TABLE_READS_PLAIN) | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 630d154f | Promoted arguments: records of filled tables without the counts too | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| a42cd79e | Fed heap: what the card's programs write over is not known as sent any more | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| ed705919 | Card heaps made ahead, copies held as one set, small announcements through 32 shards | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| fac97d7a | LARP_SUBMIT_EARLY: the first lists of a submission go to a card with nothing to run | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| ebd0f053 | Fed heap: the card's writes looked at only where write-backs were compared; LARP_HEAP_HELD_SET off | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 2183368b | Fed heap: of the card's writes only views that say what they write are believed; LARP_SUBMIT_EARLY off | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 445a68bc | Large ray-tracing scratch kept and made ahead; the heap pass's look-ups can begin with the frame's first list | **ported 12/26** | the bench for builds is kept and grows by doubling; no drive showed a wait after the start |
| 65d9dcd7 | Six tests that had fallen behind the code | tool | tool, test or count |
| e959d004 | Leave out table, view and lookup work nobody uses | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| b6c1c93d | Leave out mesh draws of no groups; read stored assets in place | **ported 12/26** | stored data read in place; "meshes of no groups" stays out: the renderer owns that code and skips them itself |
| 980aa173 | Leave empty mesh records to the card; compare records with the card's copy | **partly** | comparing with the card's copy is the translator's; the rest is the renderer's own |
| e628383a | Run the title's job workers in a loop of ours, one line for both groups | active | title code: same patches run (log: title cuts, CAS->lock add, tan, scan, caches, lighting split) |
| 4f9d11bd | Wake one job worker at a time in our loop | active | title code: same patches run (log: title cuts, CAS->lock add, tan, scan, caches, lighting split) |
| e69c8ced | Give frame memory out from each thread's own block; ask for tables ahead | **ported 12/26** | was inert there: blocks end at the renderer's own turn of the frame heaps (cca20fa6) |
| 93841e73 | End frame memory blocks where a frame really begins | **ported 12/26** | was inert there: blocks end at the renderer's own turn of the frame heaps (cca20fa6) |
| 6584eb94 | Thread blocks for the top of the frame heaps only, ended at our flip hook | **ported 12/26** | was inert there: blocks end at the renderer's own turn of the frame heaps (cca20fa6) |
| 2397fb1a | Leave asking for tables ahead off: no gain in the trace | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| fae0e177 | Frame memory from each thread's own block by default | **ported 12/26** | was inert there: blocks end at the renderer's own turn of the frame heaps (cca20fa6) |
| 64639857 | Ask for all a bind reads of a pipeline where the title sets it (LARP_PLAN_AHEAD) | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 951d7f25 | A bench of what standing a table's list costs, off the game | tool | tool, test or count |
| f3a78c47 | The bench of a table's list also with tables another core wrote | tool | tool, test or count |
| 243c16ee | Leave off the hints for staged views: finding them costs more than they save | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| dc8de36e | The bench of a table's list as a small program of its own | tool | tool, test or count |
| 5ddda335 | The bench of a table's list by the kind of its entries | tool | tool, test or count |
| a74e7c3e | Constants of a table by their place, and switches turned within one run (LARP_AB) | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 80a71a6c | Texture uploads recorded as they land, and changes of visible textures paced | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
| 1eaa257d | A stored zlib result has its bytes checked once, not at every read | **ported 12/26** | sum looked at once in a run (store.rs `right`) |
| ce6f8043 | Every storage request to a file on demand (LARP_READ_LOG) | **MISSING** | reading and unpacking go through the direct renderer's own readers: our unzip store, libdeflate from clang-cl and spin are not used there |
| 193d332f | What the title stops using stays loaded for some seconds while memory is free | **ported 12/26** | was inert there: now asks the renderer how much room there is (cca20fa6) |
| 4f29bd14 | An unpacked ray-tracing structure can be a copy of the build before it | **open, off in the play build too** | 0.17 ms of the card a frame there; for the card work (LARP_RT_ONE_BUILD) |
| 01433074 | Tile mappings can run on a queue of their own, beside the drawing | not needed as code | work of the translator itself: that cost is gone there; the principle is in V7-DIRECT-IDEAS.md C |
