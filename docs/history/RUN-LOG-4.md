## 2026-12-24 ~08:10-09:25 local: queued present, image data in large pages, final V7 build 375929C1 (fast-drive-short)

Source: `vodka077v5` branch `v7/stack`, local commit f2000760 (not pushed). Build: `bin\larp-134-v7fin.exe` = **375929C1** (profile of 58b43949, fat LTO, one unit, native; 12 min, 0 hardware errors; pdb in `victory-cache\xperf\pdb-v7fin-375929C1`).
NOT the default of `manual.ps1` yet: that is still v7h 585429AD. v6 exe back to 121B4579.

| Build and track (tag) | drives | real fps | slowest 5% ms | time <30 fps | CPU ms/frame | CPU W | load | busiest |
|---|---|---|---|---|---|---|---|---|
| **375929C1**, 720p short (fn1) | 3 | 38.8 | 32.7 | 6.2% | 450 | 157 | 53% | 72% |
| play build 585429AD, 720p short (fn1) | 2 | 37.8 | 35.1 | 10.6% | 474 | 158 | 55% | 75% |
| **375929C1**, 720p full fast-drive (fl1) | 1 | 40.4 | 30.9 | 3.5% | 407 | 145 | 53% | 66% |
| play build 585429AD, 720p full fast-drive (fl1) | 1 | 39.7 | 32.8 | 6.5% | 422 | 145 | 54% | 70% |
| **375929C1**, 4K out, 1080p inside, short (fk4) | 2 | 30.5 | 38.5 | 35% | 446 | 145 | 42% | 56% |

- Generated pictures, full drive: within 2 ms of half the real frame time: 72% of them (play build 68%); shown 80.8 a second.
- **`LARP_LARGE_CODE_PAGES=data` (new, on by default):** the game image's 66 MB of data in 2 MB pages, its code left in 4 KB ones. Quick builds, 5 drives each (hd1, hd2): 38.0 against 37.8 fps, 483 against 487 CPU ms. `=1` moves the code too and is 2 fps slower; `0` off.
- **`LARP_PRESENT_AHEAD=1` (branch `v7/present-ahead`, not in the build):** the present queued behind the submissions. The game's thread waits 0.1 ms there in place of 13-15 ms, and the frame rate is the same (37.6 against 37.5; with XeSS's present on its own thread 37.8; without frame generation 37.9).
  So at 720p the game's own chain of jobs sets the pace, not our submission thread. Do not look for more in present, prep or the translators.
- **The game's hot spots:** read `258b150`, `35a3b80`, `4d9c460`, `1cd7bf0`, `33cc0`, `23e01c0`: all wait for one cold address, but for `23e01c0` (boxes against planes, already 4 at once, 1.6 ms).
- **Picture check:** 7 pairs of moments, the new build against the play build, and two bursts of 6 pictures 50 ms apart: nothing missing, no flicker (`drive_shots.ps1 -Burst 6`).
- **Trap:** a build reads the sources as it goes. Build from the separate checkout `runners\vodka077v5-build` and edit in `vodka077v5`.

- **LLVM linker (ld1; same source, `-Clinker=lld-link`, 1DD58C75):** 39.0 against 39.05 fps, 445 against 444 CPU ms (3 and 2 drives). No gain, not used.
- **Disk store of unpacked data:** holds only 478 MB in V6's cache. It leaves 16 GB of the drive free and D: had 7-20 GB, so yesterday's test of it (tag g, setting gc) may have stored little. Repeat with room.

## 2026-12-24 10:00-10:57 local: 4K shaders, registers, unpacked data on the SSD (exe 375929C1)

- **larp #725's replacements (four shaders not in our pack), 4K (rp1):** 8bbcbda6 takes 0.7-1.7 ms a frame with it against 0.2-0.8 with our translation; 29.0 / 29.5 fps against 29.8 / 29.6. Not taken. (Test pack: `bin\shader-replace-v7x`.)
- **Registers of the timed compute shaders** (`victory-cache\scripts\spill_rank.py`, `profile_sweep.py`; offline translation is byte for byte what the game runs): none of those measured writes registers to memory.
  8bbcbda6 is at 144 (console 141); the 253 of the old saved copy (12/05) is history. 21 profiles over 25 programs: only d894b34b gains waves, 86 -> 64 registers (11 -> 16 waves).
- **d894b34b80070ea1 = BalancedWide:** 0.44-0.58 -> under 0.17 ms a frame in the last part of the 4K drive (pr1, two drives each); fps the same within noise (30.3 / 30.1 against 29.9 / 30.2). Validator passes, pictures the same. In source `v7/stack` 0da84f0e, NOT in an exe yet; until then `LARP_SHADER_PROFILES=d894b34b80070ea1=BalancedWide` (first start checks the shaders again, about 2 minutes).
  Not shadow-tested. The RDNA 2 table of checked translations was already out of step with our private changes; regenerate before any release.
- **GI a53a7977 = AggressiveRemat:** no difference on this night drive (0.17-1.05 ms both).
- **Green picture at the road sign:** the camera flies through a sign; one shown picture mixes sign and road, gone within 50 ms. The default shaders do the same.
- **Unpacked data kept on the SSD (zs1, 4 GB store, already full at the first drive):** 39.4 / 38.8 / 38.6 fps against 38.9; 442 / 449 / 449 CPU ms against 452. No gain. This corrects the note above that the earlier test may have lacked room.
- Pixel shaders were not measured: rga refuses them without their pipeline's formats.
- **Deleted (user's yes):** caches of V1-V4, Larp, Larp-amd124, Larp-amd2; old traces, PIX captures and shader dumps in `victory-cache`. 136 GB free after. Kept: `pf1-*`, `shaders-v2`, pdb folders.

## 2026-12-24 10:57 to 12:55: new build, shader validation, what the uploads really carry

- **larp-134-v7fn2.exe ADACA1F2** (v7/stack 0da84f0e, PGO, fat LTO, 12m52s, 0 WHEA): V7 with d894b34b on fewer registers. Candidate for the play default.
- **Shader d894b34b80070ea1 validated.** It is a water-ripple simulation, so its output is empty on streets.
  - In the game (`LARP_SHADOW`, V4 shadow test ported to V7 on worktree vodka077v5-shadow): SAME every time at night, noon, overcast and on the coast, but always with an empty output; the control program fd465200 SAME with content every time.
  - Off the game (`victory-cache\scripts\dxilcmp\cmp_d894.cpp`, runs both translations on the RX 6800 with made-up inputs): 67,108,864 points, 77.7% not zero, 5 differ, each by the last bit of a 16-bit float.
  - Tracks added for the bench (zones): fast-drive-day (noon), fast-drive-overcast (noon), fast-drive-fog (night). Virage knows only sunny, overcast, fog; no rain.
- **Copy waits at 4K.** cw1, spinning 2 ms on the sending thread: copy wait 1.51 -> 0.92 ms, fps 29.5 against 30.2, pacing worse. Moves the wait, does not remove it.
- **Early copies with work in the air** (`LARP_HEAP_EARLY_IDLE=2`, + `LARP_OWNED_EARLY=1`), 4K, ec1 and ec2: copy wait 1.5 -> 1.0-1.2 ms, after the present's copy 1.1 -> 0.7; card total 30.5 -> 30.9; fps the same (29.8 against 29.9); evenly spaced frames 84-88% against 79-81%; CPU +10 to +25 ms a frame. The waits fall but the copies slow what runs beside them: fewer bytes first, then earlier. Kept, off.
- **What the fed graphics heap sends** (diagnostics build, `LARP_HEAP_CHECK=1`, counts per frame): about 32 MB, 73% of it bytes the card already held.
  - Transient pages at release 14.7 MB, 10.5 of them unchanged: whole 128 KB pages went up though a context fills them from the top down and leaves most early. `LARP_TRANSIENT_USED=1` hooks the four places where a context leaves its page (title+0x49b0, +0x31b90, +0x4daa110, +0x4fb3b70) and sends from the cursor: **14.7 -> 5 MB**. Heap check: same notes as without, none in the transient pool.
  - Two write-backs over 1 MB (frame heaps), 16-18 MB, 85% unchanged: `LARP_HEAP_UNCHANGED=1` compares with what was last sent and sends the runs that differ. Offline 1.59 ms against 0.89 ms for a plain copy into ordinary memory, 9.4 MB block, 15% changed.
- Commit 8e1d4ea5 (v7/stack, local). All switches off by default until measured.
- "Card busy 98%" in the sensors counts waiting in a queue as busy; judge the card by `cardsum.py` / `carddiff.py` (LARP_CARD_TIMES), not by load.
- Mistake to avoid: do not reuse a bench tag, and wait on the full label (`^pu1-4-p4 `), or two drives start together.

## 2026-12-24 12:55 to 13:40: the upload cuts measured; what the buffers carry

- **Play build switched** (user's yes): `manual.ps1` default is larp-134-v7fn2.exe ADACA1F2 (was larp-134-v7h.exe 585429AD). Copy of the old script: `@WORK@/old\manual-before-v7fn2-20261224.ps1`; exe archived `@WORK@/old\larp-134-v7fn2-ADACA1F2.exe`. Check drives (nb1): 720p 39.5 fps, 4.7% below 30, 438 CPU ms, 158 W / 53% / busiest 72%; 4K 30.4 fps, 36.1%, 440 ms, 145 W / 41% / 56%; no ERROR.
- **Written part of transient pages** (pu1, 4K, two drives against one): 29.8 / 30.0 against 29.7 fps, 501 / 501 against 517 CPU ms, 42-45% against 48% below 30.
- **Both heap cuts** (nb1, 4K): 30.2 / 30.2 against 29.7 / 29.8 fps; below 30: 38 / 38% against 47 / 46%; evenly spaced 83 / 85% against 79 / 76%; CPU 516 / 507 against 508 / 498 ms, 153 W / 47-48% / 57% against 152 W / 46% / 57%. Copy wait 1.17-1.19 against 1.60-1.71 ms. Heap uploads 35 -> 12 MB a frame (the big write-backs 17 -> 4 MB in 50-76 copies). On by default from 19faee25.
- With early copies on top (`nbe4`): 29.9 / 30.2 fps, copy wait 0.93-1.09, evenly spaced 85 / 88%, CPU 535 / 518 ms. Still costs more CPU than it gives; off.
- **Buffer objects and taken buffers** (count in a diagnostics build, ob1): 16.9 MB a frame of objects, 91% as the upload before; 8.0 MB of taken buffers, 95%. About 30 buffers of 0.5 to 2.5 MB, closed every other frame.
  - `LARP_OBJECT_CHANGED=1` (02b129b3, `shadow/changed.rs`): a copy closed often keeps what it last sent and sends the runs that differ: 15.7 MB compared, 0.58 MB sent in 24 copies; 33 MB kept in RAM. Whole copy queue about 68 -> 24 MB a frame.
  - Taken buffers stay whole: the card writes those too, so what was last sent does not say what the card holds.
  - Pictures of a drive (stills and bursts of 4): complete, steady.
- **larp-134-v7up.exe 7D424ACF** (19faee25, PGO, fat LTO, 14m19s, 0 WHEA): has the heap cuts, not the buffer one. pdb `victory-cache\xperf\pdb-v7up-7D424ACF`.

## 2026-12-24 13:40 to 14:45: marks instead of copies; all upload cuts measured together

- **Buffer cut, with copies kept (co1, 4K):** 30.5 / 30.5 fps against 30.4 / 30.3; below 30: 33 / 34% against 34 / 36%; CPU 509 / 504 against 498 / 513 ms. Small alone. With early copies: 37 / 39% below 30, 509 / 531 ms: still no.
- **Finding what changed, off the game** (9.4 MB, 10% of blocks changed, cold caches): old copy beside, through 4 KB 1.48 ms; AVX2 straight 1.24; **64-bit marks per 256 bytes by AES rounds 0.80**; by 32x32 multiplies 0.86; a plain copy of the bytes 1.11. Marks need no second copy of the bytes (33 MB for the buffers, the heap's range besides). No repeats among 37,426 one- and two-bit changes and 127,937 near-zero blocks.
  In the source from 349a2652: `safecopy::marks_known` (behind the same fault handler as the copies), used by `heapfeed/unchanged.rs` and `shadow/changed.rs`. 111 unit tests pass.
- **All three cuts on against all off (mk1, quick build v7eh, no ERROR in 12 logs):**

| | fps | below 30 | CPU ms a frame | CPU W / load / busiest | copy wait, ms |
|---|---|---|---|---|---|
| 720p, off (3) | 37.6 / 37.8 / 37.9 | 11.6 / 10.2 / 9.7% | 492 / 488 / 486 | 157 / 56% / 71% | |
| 720p, on (3) | 38.9 / 38.6 / 38.9 | 7.2 / 8.3 / 6.9% | 484 / 489 / 478 | 158 / 57% / 72% | |
| 4K, off (2) | 30.0 / 30.0 | 42 / 44% | 497 / 494 | 151 / 45% / 56% | 1.51 / 1.71 |
| 4K, on (3) | 30.5 / 30.4 / 30.3 | 32 / 35 / 37% | 492 / 487 / 500 | 152 / 45% / 56% | 0.93 / 1.01 / 0.91 |

  Pictures of a drive (stills and bursts of 5): complete, steady. **On by default from 23e8c1bb** (`LARP_OBJECT_CHANGED=0`, `LARP_HEAP_UNCHANGED=0`, `LARP_TRANSIENT_USED=0` go back).
- **larp-134-v7ma.exe 28D4A649** (23e8c1bb, PGO, fat LTO, 12m18s, 0 WHEA), archived in `@WORK@/old`, pdb `victory-cache\xperf\pdb-v7ma-28D4A649`.
- **Unzip without the checksum:** 4% less unzip time on 542 streams (180.5 against 187.7 ms), about 0.1% of a frame's CPU. Not taken: the checksum is what tells an incomplete read, which is then read again. Patch `@WORK@/old\unzip-no-checksum-20261224.patch`. Do not repeat.
- **The game's hottest single instructions** (4d9efd0, 4b40, 1d7580, 47dc0) all wait for memory; none is slow arithmetic.
- **The taken buffers (8 MB a frame, 95% the same) must be sent again:** shaders rewrite them in place, the upload resets them. Idea open: a clean twin in card memory, changes sent to it, reset by a copy inside the card.

## 2026-12-24 14:45 to 16:00: new build measured, SSD store again, card-side resets, what frame generation costs

- **larp-134-v7ma.exe 28D4A649 against the play build ADACA1F2 (ns1, 720p, three drives each):** 40.2 / 40.5 / 40.4 against 39.1 / 39.3 / 38.9 fps; below 30: 3.3 / 3.6 / 2.9 against 3.7 / 4.7 / 4.1%; CPU 450 / 443 / 442 against 451 / 450 / 455 ms, 158 / 158 W, load 54-57 / 54%, busiest 73 / 73%. Daylight drive (dy1): 41.7 fps, 2.6%, 427 ms, 161 W, 54%, 74%, no ERROR; pictures by day and (quick build) by night complete and steady. NOT yet the play default.
- **Unzipped data kept on the SSD (`LARP_DSTORAGE_STORE_ZLIB=1`, 20 GB, no rotation), three drives after the one that filled it:** 40.2 / 40.1 / 40.4 fps (the same), CPU **428 / 432 / 419 against 445 ms (-4%)**, 156 against 158 W, load 52-54%, busiest 73%. Corrects the two "no gain" notes above: it saves CPU, not frames. The store takes 15 GB. Same route each time: a first visit gains nothing. Single long frames (50-135 ms) come in every setting, each with another cause.
- **Clean twin for buffers the card writes (`LARP_TAKEN_TWIN=1`, ad6c8ea4, off):** 7.8 MB a frame reset by the card instead of sent. tw1, 4K: 30.5 / 30.6 / 30.2 against 30.3 / 30.3 / 30.4 fps, CPU 487 / 494 / 502 against 511 / 503 / 491 ms. Within the noise alone.
- **Two lighting shaders with fewer registers** (48e74d16cbfa45e3, 1cd9bc634417a981 = AggressiveSinkRemat; nt1, 4K): card 30.09 / 30.21 / 30.27 against 30.37 / 30.32 / 30.36 ms; fps the same alone.
- **The three together (st1, 4K, three each):** 30.6 / 30.6 / 30.6 against 30.1 / 30.4 / 30.2 fps; below 30: 33 / 32 / 31 against 39 / 35 / 37%; CPU 467 / 484 / 489 against 501 / 496 / 498 ms; 149 / 150 / 150 against 152 / 152 / 152 W, load 44-46 / 46%, busiest 54-57 / 56%; card 30.26 / 30.05 / 29.99 against 30.42 / 30.34 / 30.51 ms. **To put on by default in the next build** once the two lighting shaders have had their picture check.
- **Frame generation costs 4.0 ms of card time a real frame at 4K** (nt1: 26.24 / 26.44 against 30.35 ms; 34.4 / 34.0 against 30.3-30.6 fps; CPU 451 / 464 against 450-467 ms, 153 / 154 against 148 W).
- **XeFG told that the picture stays valid (`LARP_XEFG_KEEP_PICTURE=1`, off):** the present's copy 0.91 -> 0.78 ms, but worse overall in all three pairs: 30.1 / 30.1 / 30.1 against 30.5 / 30.3 / 30.5 fps, card 30.44 / 30.58 / 30.68 against 30.40 / 30.23 / 30.11 ms. Probably the copy or a slower read moved to its own queue, which runs beside the next frame and is not in the item list. Not tried: depth and motion vectors the same way.
- **Read, not taken over: fablinoo/kelvaroq (GPL-3.0).** Its memory work is mostly for cards short of VRAM. One idea for here: "direct reads", `OpenExistingHeapFromAddress1` over the title's own memory, so that the card reads rarely read buffers in place with no copy. Other repositories of that name are reported as malware: do not download.

## 2026-12-24 16:10 to 17:45: stacked build, frame generation taken apart, fixed CPU clock

- **Play build is `larp-134-v7ma.exe` 28D4A649 since 16:09** (user's yes; `manual.ps1` before: `@WORK@/old\manual-before-v7ma-20261224.ps1`).
- **`larp-134-v7st.exe` 71C423FC** (8c7b6eb0, PGO fat LTO, 0 WHEA; archived): twins and the two lighting profiles on by default. Pictures by day clean; night still to look at. Its shader settings list changed, so the first start translates the shaders once (2 min).
- **DRIVES RUN AT A FIXED 2.30 GHz FROM 17:22 ON** (`ab_interleave.ps1` turns turbo off and back on; `-Turbo` for the old way). Not comparable with earlier ones. The owner's idea, to take the CPU power limit out. Windows ignores a 2.6 GHz limit on this Xeon. **If a batch is cut off, turn turbo on again** (`PERFBOOSTMODE` 2; `manual.ps1` does it too).
- **What the clock is worth at 4K:** heavy part 30.7 -> 29.2 fps, frames over 50 ms 3 -> 20 a drive, CPU 147 -> 99 W, load 42 -> 54%, busiest thread 56 -> 68%, card waiting for unsent work 0.1 -> 1.5 ms. No thread is full: a chain of short jobs over several threads sets the pace. Full route at 2.3: 31.0 fps, 99 W.
- **Frame generation's 4 ms at 4K (fg1, turbo; base sb4: 30.8 / 30.7 / 30.6 fps, card 30.16 / 30.20 / 30.38, CPU 431 / 443 / 461 ms, 147 / 146 / 149 W, load 43%, busiest 56%):**
  - XeFG reads our depth and vectors without its own copy (`LARP_XEFG_KEEP_INPUTS=1`): 30.7 / 30.9 / 30.7, card 30.12 / 30.02 / 30.19. Small, in the noise; off.
  - Interface not kept apart (`LARP_XEFG_WHOLE_PICTURE=1`): 30.9 / 30.9 / 30.8, card 29.88 / 29.97 / 30.10. A real 0.27 ms, but the interface moves with the picture: measuring only.
  - Its queue at normal priority: 30.6 / 30.6, card 30.25 / 30.12. Nothing.
  - Depth and vectors are at the render size already. What is left is the generator itself.
- **Holding graphics on the CPU for the copies (`LARP_COPY_WAIT_SPIN_US=1000`, qk1, 2.3 GHz):** copy wait 1.3 -> 0.3 ms, but "sent, not begun" 0.3 -> 1.1: 29.1 / 29.4 / 29.1 against 29.1 / 29.3 fps. Moved, not removed. Off.
- **Snapshot slabs** were cleared whole (26 x 256 KiB a frame) for slots that fill a fifth: now only what is used (9a1adbcf, on, too small to measure).
- **Depth twins, 0.8 ms a frame (`LARP_TWIN_LOG=1` with card times):** a 3840x2160 depth texture twin -> depth once a frame; the 1920x1088 stencil plane three times (twin -> depth, depth -> twin, twin -> depth; the middle one looks avoidable: only dispatches in between, and `TwinSync` skips textures with a depth plane); shadow maps 2048, 1024, 512 x 3.
- **Card time that is the layer's own, st4:** ray-tracing builds 1.90, FSR 1.60, waits for the copy queue 1.15, between lists of one submission 1.00, depth twins 0.82, list starts 0.57, mip copies 0.30, present's copy 0.24 (`victory-cache\scripts\layercost.py <label>`).
- **Console:** no public timing by pass. With its cap off by a bug a Series X averaged about 36 fps at 1440p internal.
- **A drive froze while loading (fg1-5, 16:38):** every thread suspended, 0% CPU, no error; the bench ended it after 15 min. Not a lock of ours as far as the stacks show; cause unknown. Dump: `victory-cache\dumps\hang-v7st-20261224-1638.dmp`.

## 2026-12-24 17:45 to 18:20: rdna3-tester pack done, night pictures, stencil skip

- **`to-team\vodka-v7-rdna3-tester-20261224.zip`**, 237,343,283 bytes, SHA-256 C5E0F7843D9A087E7FEFFC96432D26FCE512FDFC0F7BF7BBAD3F423566C68283. Exe `larp-134-pgo.exe` = v7st 71C423FC. 2321 files, each read back identical. No cache, no save. Source, 74 patches, PGO profile, docs, CSV and 508 raw runs inside.
- Tried here from its own folder: cold start 3 min, drive 39.2 fps (720p internal, turbo on, CPU 150 W, load 57%, busiest 73%), one `improve.py` round, `play.ps1` to the menu with an empty data folder. Not tried on the 8700G / RX 7800 XT.
- Two faults found by that and fixed: the administrator check stopped `ab_interleave.ps1` at once; `improve.py` did not fill a disk cache before judging it. The second fix was only checked by starting the script, not by a round.
- **v7st pictures by night clean** (sp3, `reports\shots-1224\st-night3`), by day clean (sp2). Looked at by eye, no matched reference frame.
- **Stencil skip (`LARP_STENCIL_SAME`, v7el, sl1, 2.3 GHz, 4K):** on 29.5 / 29.3 / 29.4 fps, off 29.5 / 29.3 / 29.3; under 30 fps 45.0 / 47.3 / 46.1% against 45.2 / 47.2 / 46.8%; over 50 ms 17 / 13 / 12 against 15 / 18 / 26; CPU 593 against 597 ms, 99 W, load 54%, busiest 67 / 68%; card 30.09 / 30.28 / 30.20 against 30.11 / 30.15 / 30.05. **No gain shown**: the judge's "better" rests on one drive with 26. The per-copy timing looks the same both ways too, so whether the copy is cut is unproven. Off by default.
- One drive (qk1-6) failed: the bench could not make its script camera. Left out.

## 2026-12-24 18:20 to 20:50: hunt for what keeps threads under 100% (see FAST-DRIVE-TESTING.md, same heading)
- Not reached. Cause found: the frame is one chain of jobs that hops over ~95 threads' turns; placement, more or fewer workers, the card, sleep states, uncore clock and frame caps are ruled out with drives. Play build unchanged (v7ma). Next: BIOS Early Snoop (user), mips::residency_update on the render thread, async compute beside 8 recorders.

## 2026-12-24 21:05: thread hunt, cache pressure and hand-overs
- Both measured, both small (at most ~1% and ~2%). Details in FAST-DRIVE-TESTING.md, 20:40 to 21:05. No build or play setting changed.

### 21:00 to 21:25: texture releases moved off the render thread (`LARP_MIPS_LATER=1`): no change in fps

- Trace th1: in 104 of 594 frames the pool threads stand still 3 ms or more, and in the starts looked at they wait for `mips::residency_update` on the render thread. Its cost is spread over ~45 functions.
- New `crates/larp-gpu/src/later.rs`: handle releases and freed view slots go to thread `larp-mips-later`. Off by default, NOT committed (vodka077v5 working tree). 181 focused tests pass. Quick exe v7lt 5023891A.
- Drives lt1, 5 each, 720p, 2.3 GHz: off 34.7 fps, 563 CPU ms, 104 W, busiest thread 74%; on 34.7 fps, 565 ms, 105 W, 74%. Over 50 ms 2.6 -> 1.6 a drive, inside the spread. Pictures not checked.
- Quick exes (no fat LTO, no PGO) run ~2 fps under v7st: compare them only with themselves.
- Stopped here at the owner's request (they play now).
- 21:43: play default is now larp-134-v7st.exe 71C423FC (user's request); before: @WORK@/old\manual-before-v7st-20261224.ps1. Turbo on.

### 21:40 to 22:00: why a "busy" thread still does little (no build, no drive)

- **Read together with the 12/23 counters (V7g): game threads finish 0.64 instructions per cycle with 6.0 last-level misses per 1,000.** At 2.3 GHz a RAM read of ~110 ns is ~250 cycles, so 6.0 misses are up to ~1.5 of the ~1.56 cycles an instruction takes. Upper limit: waits overlap. So the wall is most likely RAM delay, not scheduling. 2 MB pages gave ~1%; the misses are flat over the title's code.
- CPU runs with no microcode update (registry: Update Revision 0). One NUMA node, so Cluster on Die is off or not in effect. 4 x 16 GB DDR4-2133, one per channel.
- LibreHardwareMonitor's driver (PawnIO) answers only a few registers; it returned 0 for prefetchers, uncore ratio and C-states: "not allowed", NOT their value.
- **Early Snoop:** the published 12% is from a TWO-socket system. No figure found for one socket: the gain here may be smaller or nothing. No source found for the X99-T8's menus.
- `manual.ps1` starts v7st by default now.

## 12/24 22:00 - 12/25 01:20: traces found Windows moving memory during drives (V7 quick exe v7tr 873AB52B, 2.3 GHz, 720p)
- **CPU map of v7st (profiled, 554 ms a frame):** title code ~240, our exe 197 (draw translation 108, byte compares/copies 17, Opus/CELT/SILK 13, file loading 14 with the copies it causes), kernel 39, AMD driver 30, vcruntime 15.5. RAM trips: title 56%, ours 26%.
- **Opus repeats (ar1):** 31% decoded before; keeping them costs more RAM than it saves. Parked.
- **Three trims, each its own switch, off by default, not committed:** `LARP_FORGET_QUIET=1` (shared counters only touched while a write-back is compared; 97 -> 9 ns), `LARP_SHAPE_SLIM=1` (AES marks for shapes, a quarter of the table; 100 -> 85 ns), `LARP_INFLATE_ASK_FIRST=1` (cache asked before the copy). tr1 (5 against 4 drives): 34.4 against 34.8 fps, 566 against 559 CPU ms: no difference in totals. Traces (tp1, tq1): the first two make their own functions ~2 ms a frame cheaper in every drive; the third shows no clear saving.
- **First explanation (our allocator's 200 ms purge delay) was WRONG:** 10 s changed nothing (tq1).
- **Page-moving bursts:** in 10 of 24 drives a Windows worker (`MiRebuildLargePages`, woken by `MiWorkingSetManager` or `MiUnlinkFreeOrZeroedPage`) moves pages for 3-16 s; core interrupts cost ~30 ms of CPU a frame against ~1; 29-32 fps against 33-36 on the same stretch. Mostly when free memory runs out, but one burst came with 12 GB free (tm1-2), so the exact trigger is open.
- **No 2 MB pages (ts1, 4 each):** no bursts, but 32.2 against 33.6 fps, 594 against 580 CPU ms. 2 MB pages stay.
- **Unzip cache 2 GB in place of 12 (`LARP_INFLATE_CACHE_MB=2048`, with the SSD store on):**
  - tm1, short, 4 each: 33.9 against 33.8 fps, 575 against 579 CPU ms, 105 W, load 60-62%, busiest 73%, 7.5 GB less RAM.
  - tn1, full drive, file cache filled first, 3 each: **37.6 / 37.6 / 37.6 against 37.1 / 37.3 / 37.3 fps**, 508 / 505 / 508 against 515 / 510 / 508 CPU ms, 105 W, load 60%, busiest 74%, under 30 fps 15.8 against 18.2%, over 50 ms 3.0 against 7.3; no burst in 3 drives against 2 in 3; ~10 GB less RAM. Not tested with the store off (as in play now).
- `make_room.py` before tm1 also changed its base drives: that test says little about it.
- **Rule from the owner:** no sound idea is dropped on totals; every A/B is traced (`victory-cache\scripts\traced_ab.ps1`, `prof_groups.py`, which leaves burst seconds out).

### 12/25 02:20: twelve ideas dropped earlier, retested with traces (rr1; v7tr 873AB52B, 2 GB unzip cache, 720p, 2.3 GHz, short drive, 2 each, base 4)
Base tc3: 34.6 fps, 565 CPU ms, 104 W, load 60%, busiest 74%. No Windows burst in any of the 28 drives.
| Idea | fps | CPU ms | W / load / busiest | What the trace says |
|---|---|---|---|---|
| `LARP_CARRIERS=1` | 34.7 | **551** | 104 / 59 / 73 | -10.6 ms profiled: ours -4, driver -1.9, kernel -0.8, vcruntime -0.6, D3D12 -0.6. WORKS |
| `LARP_LARGE_HEAP_MB=6144` | 34.9 | **557** | 104-105 / 60-61 / 74-75 | -6 ms profiled: ours -5 (map and tree walks), kernel -1.7. WORKS |
| `LARP_THIN_THREADS=6` | 33.6 | 549 | 102-103 / 57 / 87 | -24 ms profiled, but the translators become the busiest threads |
| `LARP_HEAP_DIRECT=1` | 33.3 | 602 | 104 / 62 / 72 | own copies fine; +18.5 ms in ntdll and +3 in lock_contended: threads fight over a lock |
| `LARP_OBJECT_DIRECT=1` | 32.9 | 545 | 101-102 / 57 / 68 | -25 ms profiled, but 24 frames over 50 ms against 3: something waits |
| `LARP_HEAP_SCATTER=1` | 33.1 | 558 | 102-103 / 58 / 70 | sorting and spans +4 ms; 31 frames over 50 ms |
| `LARP_PRELUDE_UPLOADS=1` | 33.7 | 572 | 103-104 / 60 / 72 | nothing cheaper but marks -0.9 |
| `LARP_CARD_PRELUDE=1` | 34.4 | 574 | 104-105 / 61 / 74 | nothing cheaper |
| `LARP_JOIN_WAKE=1` | 34.4 | 563 | 104 / 60 / 73 | no change anywhere |
| `LARP_MIPS_LATER=1` | 34.7 | 565 | 105 / 61 / 74 | no change anywhere |
| compact copies + striped sweep | 34.6 | 559 | 104-105 / 60 / 73 | the copy routine costs the same under its other name |
| `LARP_THIN_SPIN_US=0` | 34.6 | 559 | 104-105 / 60 / 73 | no change anywhere |

### 12/25 02:50-03:20: the winners stacked (sk1), and what the submit thread waits for (tw9)
sk1 (v7tr 873AB52B, 4 drives each, traced, 720p, 2.3 GHz; all with the 2 GB unzip cache; no Windows burst in any):
| Setting | fps | CPU ms | under 30 | >50 ms a drive | W / load / busiest |
|---|---|---|---|---|---|
| tc3 (base) | 34.5 | 563 | 26.7% | 5.0 | 104 / 60 / 72-73 |
| **sk8** = `CARRIERS=1; LARGE_HEAP_MB=6144; SHAPE_SLIM=1; FORGET_QUIET=1` | **35.6** | **540** | **20.6%** | **0.8** | 104-105 / 59 / 73-76 |
| sk7 (sk8, 7 translators) | 34.8 | 539 | 26.4% | 3.8 | 103-104 / 58 / 73-76 |
| sk6 (sk8, 6 translators) | 34.1 | 530 | 29.4% | 3.2 | 102-103 / 56 / 80-84 |
Trace of sk8: -23 ms (ours -13.6, driver -2.1, kernel -2.7, vcruntime -1.2, title -1.8), nothing dearer.
- The trims are commit `fab06a1b` (private `v7/stack`, not pushed). Full larp-gpu + larp-hle tests: 7 fail, and the same 7 fail on the untouched `c3d02f76`.
- `CARRIERS=1` still needs its picture check (stills and motion) before it can be a default.
- **tw9 (`LARP_THIN_TRACE_MS=4`):** a submission over 4 ms names 32 lists, 28 of them unfinished as it comes (p50); `larp-submit-ahead` sleeps 5.7 ms (p50; 8.8 p90) and translates nothing (`inline_lists=0`): since submit-ahead it finishes batches with `steal=false` because of its stack size.
  Lists whose longest chunk is over 4 ms: 21-23% of the waits in tc3, 4% in the stack.
- New switch `LARP_THIN_SUBMIT_HELP=1` (not committed): that thread gets a worker's 8 MB stack and translates the smallest queued list while all workers are busy. 292 tests pass. Exe `larp-134-v7th.exe` 8782A766 (quick). Traced test sh1 running: sh0 base, shh helper, s24 `LIST_SPLIT=24`, s10 ten translators, shx helper + 24.

### 12/25 03:20-04:15: help from the submit thread, shorter lists, ten translators (sh1), and the critical chain again (cp1)
sh1 (v7th 8782A766 quick, on top of the stacked winners, 720p, 2.3 GHz, 4 drives each, traced): 
| Setting | fps | CPU ms | under 30 | W / load / busiest |
|---|---|---|---|---|
| sh0 stack | 35.4 | 545 | 21.7% | 104-105 / 59 / 74-75 |
| shh `LARP_THIN_SUBMIT_HELP=1` | 35.3 | 541 | 21.6% | 104 / 58-59 / 74-75 |
| s24 `LARP_LIST_SPLIT=24` | 35.2 | 549 | 21.6% | 104-105 / 59-60 / 73-75 |
| s10 `LARP_THIN_THREADS=10` | 35.4 | 553 | 20.4% | 104-105 / 60-61 / 74-75 |
| shx helper + 24 (3 drives) | 35.4 | 549 | 20.1% | 104-105 / 59-61 / 74-76 |
- Left out: sh1-16-shx (load 67%, 108 W: something else ran on the PC). `sh1-2-shp` in the reader's list belongs to an older batch with the same tag.
- `thin_wait_ms` in the hitch lines can not compare helper on and off: with it on, the clock starts at the close of the lists.
- sw1 (4 drives) logged nothing: `LARP_LOG=info` was missing. No result from it.
- **cp1, critical chain (one traced drive each, so approximate):** 33.9 ms a mark without, 32.4 with the helper. The title's own threads are ~21-23 ms of it, `larp-list` ~2-3 ms, `larp-submit-ahead` 0.4-0.8. The helper makes `larp-submit-ahead` run 13.1 -> 14.0 ms a frame: it seldom gets to help.
  So the wait for translators is mostly NOT what sets the frame time. Helper: off, kept as a switch.
- New tool `victory-cache\scripts\chain_where.py <pack> [rows]`: the chain by whose code runs. Runs too short for a sample (~8-10 ms of the chain, ~90-105 hand-overs a mark) are listed apart: their stacks begin in Windows and must not be read as Windows' cost.

### 12/25 04:15-04:45: why buffers in mapped card memory (`LARP_OBJECT_DIRECT=1`) made long frames (cp3: one traced drive each, stack without / with it)
- Translators asleep at `HeapPassGate::turn`: **283 -> 1,184 ms a second**. New waits in the driver: `PerNodePagingOperation::Wait` 1.7 -> 34, `WaitForSynchronizationObjectFromCpu` 1.8 -> 28, `DeallocateCB` 0 -> 15 ms a second.
- Cause: with the switch every such buffer is a committed resource of its own; the normal path places them in 8 MB heaps. The small direct slabs (48 KB, off on 16 GB cards) would not cover them: ~67 closes a frame carry 16 MB (~240 KB each).
- Fix, switch `LARP_OBJECT_DIRECT_BLOCKS` (on with `LARP_OBJECT_DIRECT=1`, `=0` for the old way): `ownedslab::mapped_buffer` places them in 32 MB GPU_UPLOAD heaps (up to 1 MB each). The CPU clears the tail of a reused slot: the usual clear by the card would run after the bytes were written in place. 142 tests pass, not committed. Exe `larp-134-v7ob.exe` E17D278D (quick).
- Correction to earlier readings of packed traces: `trace_pack.py` kept 14 frames, 6 of them the tracer's own, so waits never showed our function. It skips those now. New: `trace_drives.ps1`, `blocked_by.py`.
- Running: ob1 (ob0 stack, obd blocks, obo each on its own).

### 12/25 05:00-05:25: mapped blocks work, the idea does not pay; reading four pages at once does
- **ob1 (v7ob E17D278D, traced, 720p, 2.3 GHz):** stack 34.9 fps, 548 CPU ms, 104 W, 59%, 74%, 3 frames over 50 ms (4 drives); mapped objects in shared blocks 34.6, 559, 104-105 W, 59-60%, 74-75%, 4.5 (4); each on its own 33.2, 540, 101-102 W, 56%, 68-69%, 20 (2).
  cp4 trace: `HeapPassGate::turn` 1,184 -> 295 ms a second, driver waits gone. The stutter is fixed.
  The old "25 ms less CPU" was the frame being held up, not a saving. Its own part costs +0.8 ms: whole buffers are copied (+2.8) where the normal path compares (-2.0) and sends 3%. **Off; closed with its cause known.**
- **What the normal path costs:** 29.7 closes a frame, 25.42 MB read from memory to find 0.77 MB changed: `larp_marks_in_place` 4.7 ms.
- **`LARP_MARKS_PAGES=1`** (off by default, not committed): four 4 KB pages side by side, same marks. Off-game, 25 MB from memory: alone 1.82 -> 1.49 ms, with 12 threads reading 6.22 -> 4.32. Software prefetch alone: 5.1 at best. New test (all sizes to 200 blocks, missing pages) passes. Exe `larp-134-v7mp.exe` E46BE32C (quick). Test mp1 running.

### 12/25 05:25: mp1 tested nothing
- mp1 (v7mp E46BE32C, 4 drives each): 34.8 / 34.8 fps, 554 / 556 CPU ms, `larp_marks_in_place` 4.69 / 4.68 ms. The caller (`shadow/changed.rs`) asked for one 4 KB page at a time, so the four-page loop never ran: both sides were the same code. **No verdict from mp1.**
- Fixed: with the switch on the caller asks for 64 KB at a time. New quick exe v7mp 246481BF; test mp2.
- Lesson: before judging a switch, check in the trace that its own function changed at all.

### 12/25 05:35-06:00: the four-page read runs now, and has a second user
- mp2 (v7mp 246481BF, 2 drives each): `larp_marks_in_place` **4.71 -> 4.35 ms** a frame (spread 0.02); totals 35.3 / 35.2 fps, 542 / 539 CPU ms, 104-105 W, 59%, 73-74%. Real, 8% of the routine. Commit `bee6cf24` (private, not pushed; also holds SUBMIT_HELP and OBJECT_DIRECT_BLOCKS, off).
- Callers (cp3-1-sh0 trace): closed buffers 25 MB a frame, and the title's frame-heap write-backs (`heapfeed/unchanged.rs`) another 17 MB (4 MB of it changed), also one page at a time. The second now marks 16 pages at a time with the same switch; a page forgotten meanwhile goes up once more (safe side). 176 tests pass both ways, not committed. Exe v7mp 2E4FA579; test mp3.

### 12/25 05:55-06:20: both readers fixed, picture check of the stack, full build
- **mp3 (v7mp 2E4FA579, 2 drives each):** `larp_marks_in_place` **4.73 -> 3.99 ms** a frame (spread 0.02); totals 35.3 / 35.0 fps, 540 / 549 CPU ms, 104-105 W, 58-60%, 73-75%: within the spread of single drives. `State::bind` +1.2 (spread 0.5) in this batch; the change does not touch it: watch it in the final test. Commit `a71b9ed6`.
- **Picture check of the stack** (`CARRIERS=1; LARGE_HEAP_MB=6144; SHAPE_SLIM; FORGET_QUIET; MARKS_PAGES`, quick exe) against the base: 9 pairs of moments at night and two bursts of 6 pictures ~60 ms apart (`victory-cache\shots-1225`): nothing missing, no flicker. Day not looked at.
- Commit `2fdb23e9`: SHAPE_SLIM, FORGET_QUIET and MARKS_PAGES on by default (`=0` off). larp-gpu tests: the same 6 failures as untouched code. CARRIERS, LARGE_HEAP_MB and the 2 GB unzip cache stay launch settings.
- Full build started (tag v7su: native, fat LTO, PGO profile of 12/24), to be tested against v7st.

### 12/25 06:35: full build v7su against the play build (fb1, short drive, 720p, 2.3 GHz, 4 each)
`larp-134-v7su.exe` C447C333 (commit `2fdb23e9`, native, fat LTO, PGO profile of 12/24, 739 s, 0 WHEA).
| Setup | fps | CPU ms | under 30 | >50 ms a drive | W / load / busiest |
|---|---|---|---|---|---|
| ps0: v7st 71C423FC as played (SSD store off) | 36.4 / 36.9 / 36.6 / 36.6 | 536 / 523 / 528 / 531 | 13.7% | 2.0 | 104 / 59-60 / 76 |
| **su1: v7su, whole stack, SSD store on, 2 GB cache** | **37.5 / 37.0 / 37.2 / 37.2** | **491 / 503 / 497 / 487** | **11.4%** | 1.8 | 103-104 / 56-57 / 76-77 |
| su0: v7su, stack, SSD store off, 12 GB cache | 35.8 / 37.0 / 36.8 / 36.8 | 529 / 519 / 522 / 525 | 13.6% | 2.0 | 104 / 59 / 76-77 |
- su1: **-35 ms of CPU a frame (-6.6%)**, +0.6 fps, every drive above every ps0 drive. Most of it needs the SSD store: without it -5.6 ms and the same fps.
- One frame of 144 ms in su1 (drive 8); cause not looked at. The owner decides on the switch; day pictures still to check.

### 12/25 07:05: v7su against the play build, long drives, and day pictures
- **fl1 (fast-drive, 172 s, 720p, 2.3 GHz, 2 each):** su1 40.2 / 40.1 fps, 447 / 447 CPU ms, under 30 fps 5.1 / 5.4%, over 50 ms 0 / 1 (max 50 / 53), 104 W, load 56%, busiest 73%. ps0 (v7st as played) 39.3 / 39.5, 472 / 470, 7.4 / 7.7%, 1 / 1 (max 582 / 51), 104 W, 58-59%, 72-73%. (`fin` and `h8` in the reader's list are an older batch with the same tag.)
- The 144 ms frame of fb1 did not come back in the two measured long drives; the 582 ms one here is the play build's. Causes not looked at.
- **Day pictures** (long drive, noon part): 6 pairs of moments and two bursts of 5: nothing missing, no flicker. With the night check: the stack passes stills and motion.
- Recommended for play: v7su with `CARRIERS=1; LARGE_HEAP_MB=6144; INFLATE_CACHE_MB=2048; STORE_ZLIB=1; ZLIB_CAP_MB=20480; ZLIB_ROTATE=0`. Waits for the owner's yes.

### 12/25 07:17-07:45: shared data straight into card memory at 4K, and why it cost CPU
- **hd5 (traced, v7su, 4K out / 1080p, 2.3 GHz, 2 each):** `HEAP_DIRECT=1` 31.2 / 31.3 fps against 31.1 / 30.9; under 30 fps 25.4 / 22.5% against 27.0 / 28.0; CPU 547 / 534 against 498 / 495 ms; 98 W against 96-97; load 52 against 48-49%; busiest 66-67 against 64-66%.
- Trace: +46 ms, of it ntdll +19.5, `Mutex::lock_contended` +3.6, `written_sharded` +4.4: title threads waiting for one lock per 64 KB of the heap. The remaining +18 or so is spread over the title's and our code.
- Commit "Writers in card memory wait only for writers of the same bytes": 1 KB blocks, a stripe's taken in one step (`LARP_HEAP_DIRECT_BLOCKS`, on where HEAP_DIRECT is on; `=0` whole stripes). Tests pass both ways. Quick exe `larp-134-v7hb.exe` 0A5215ED; settings h4b (queued), h4w (whole stripes), h4k (blocks). Drives: hb1.

### 12/25 07:44: hb1, the finer lock at 4K (traced, quick exe v7hb, 2 each)
- h4b (queued) 30.5 / 30.8 fps, 550 / 534 CPU ms, 98-99 W, load 51-53%, busiest 65%. **h4k (1 KB blocks) 30.7 / 30.6, 570 / 571, 100 W, 54%, 67%.** h4w (whole stripes) 30.7, 586, 99 W, 54%, 67%; its other drive (28.8 fps, 39 frames over 50 ms, 624 ms) had Windows moving memory in 18 of its seconds: left out.
- Trace against queued: ntdll +4.87 with whole stripes, **+0.10 with blocks**; `written_all` +16.4 -> **+7.5**; whole game +30 -> +26 (spread up to 34: the parts are what counts). What is left: the bytes themselves written by the CPU, the drains (+1.5), and small rises elsewhere.
- No fps gain at 4K in this batch (hd5: +0.2). **HEAP_DIRECT stays off**; the blocks stay in the code for whoever turns it on.
- **Tool fault found:** the elevated profiler helper of the stopped batch hd4 ran on and put the sampling step back to 1 ms during drive 5, so two profiles counted a quarter. `prof_groups.py` now reads the step from the samples and `prof_at_flight.ps1` sets it before each trace. After stopping a traced batch, its helper lives on for up to 8 minutes a label.

### 12/25 08:06: dm1, dropped ideas traced (720p, 2.3 GHz, quick exe v7hb with the stack, 2 each)
| Setup | fps | CPU ms | under 30 | >50 ms | W / load / busiest |
|---|---|---|---|---|---|
| dm0 base | 34.4 / 34.8 | 557 / 547 | 31.6 / 22.7 | 7 / 1 | 102, 105 / 59 / 72, 74 |
| dmc `DEFER_CLOSE=1` | 35.3 / 34.3 | 550 / 553 | 22.7 / 24.5 | 0 / 4 | 104, 105 / 59, 62 / 75, 73 |
| dms `SNAPSHOT_SCATTER=1` | 35.4 / 35.4 | 542 / 531 | 20.6 / 21.8 | 2 / 2 | 104 / 59, 58 / 75, 73 |
| dmu `UNLOCK_SKIP_UNCHANGED=1` | 35.1 / 35.2 | 545 / 552 | 22.7 / 21.7 | 1 / 2 | 104 / 59, 60 / 74, 75 |
| dmt `STENCIL_SAME=1` | 35.5 / 35.0 | 534 / 541 | 19.2 / 23.4 | 2 / 1 | 104 / 58, 59 / 74 |
- All four "win" by a little, spread evenly over code none of them touches: the first drive of the batch (dm0) was slow. The reader's "kept" is not a result here. **From now on the first drive of a batch is a throwaway.**
- In the trace: DEFER_CLOSE and UNLOCK_SKIP change none of their own functions by more than 0.03 ms: no CPU gain, stay off. STENCIL_SAME and SNAPSHOT_SCATTER are the card's work, which a CPU trace cannot judge; STENCIL_SAME was measured on the card in sl1 (no change). SNAPSHOT_SCATTER: +0.07 ms of CPU for its table, repeated with card times as dc1.

### 12/25 08:24: dc1, SNAPSHOT_SCATTER with card times (720p, 2.3 GHz, v7hb with the stack, 4 each, first drive thrown away)
- Card a frame: **22.56 / 22.67 / 22.68 / 22.69 ms with the dispatch against 22.96 / 22.99 / 22.73 / 22.89** (-0.24, no overlap). fps 33.8 / 34.3 / 34.6 / 34.7 against 34.2 / 34.2 / 34.5 / 34.3; CPU 574 / 566 / 557 / 554 against 580 / 571 / 559 / 564 ms; over 50 ms 10 / 5 / 10 / 3 against 5 / 7 / 2 / 3; 103-104 W, load 59-61%, busiest 75-78%.
- Same speed at 720p, where the card waits for the CPU anyway ("not yet sent" ~4.4 ms, "between lists" ~6.8 ms a frame, both unchanged). Slow frames not better, perhaps worse. Next at 4K: d4c / d4s, tag dc4.
- **Reading `cardsum.py`:** "between lists" is the total idle time of the card; "not yet sent", "copy-wait" and "sent, not begun" are parts of it, not beside it. At 720p: 6.8 ms idle a frame, of it 4.4 in about one stretch a frame waiting for the CPU to send, 1.6 behind the copy queue, ~0.5 between lists of one submission.

### 12/25 08:37: dc4, SNAPSHOT_SCATTER at 4K out / 1080p (2.3 GHz, v7hb with the stack, card times on; first drive listed, none discarded)
- On (d4s): 29.9 / 30.1 / 29.9 fps, 570 / 564 / 579 CPU ms, over 50 ms 16 / 11 / 5, card 30.18 / 30.20 / 30.12, 98-99 W, 52-53%, 64-66%. Off (d4c): 29.9 / 29.9 / 30.0 / 30.1, 574 / 574 / 580 / 567, 12 / 16 / 10 / 9, card 30.21 / 30.24 / 29.92 / 29.99, 98-99 W, 52-53%, 64-66%.
- **No gain at 4K; the 0.24 ms seen at 720p did not show here. Off, closed.** Card idle at 4K 3.0-3.5 ms a frame, of it 1.0-1.4 waiting for the CPU.

### 12/25 ~09:00: where our locks and shared counters cost, and a gate that holds up the title's threads
- Draw translation is flat by line (`State::bind` 23.5 ms, no line over 0.6). Per frame at 720p: ~5,700 draws and ~2,900 dispatches, 8,500 table lists of 82,000 entries, 19% of them read by no stage of the pipeline they were built for (skipping those was tried 12/20 and judged by fps only; at most ~1 ms to win).
- Locks and shared counts in our exe: lock ~4.3, unlock ~1.9, Arc clone / drop ~2.2 ms a frame; 1.2% + 0.9% of all RAM trips. New tools: `top_callers.py` (who calls a function), `held_up.py` (how long threads are held up under one).
- **The hook around the title's global table binds let one rewrite run at a time, whatever the table (`hooks.rs`, `GlobalTableGate`).** cp3-1-sh0: title threads asleep there 2.85 ms a frame in 15.8 sleeps, spinning ~1.0 and ~0.7 in Windows for the sleeping and waking. Of 37,601 stacks in it in three traces none had one rewrite inside another.
- `LARP_GLOBAL_TABLES_APART=1` (off by default): a claim for each table. Exe `larp-134-v7gt.exe` 7C8C089E (quick). Drives ga1 running: ga0 / ga1.

### 12/25 09:20: gt1 (deep traces) and ga1x (profiled): rewrites of different tables beside each other (v7gt 7C8C089E, 720p, 2.3 GHz)
| Setup | fps | CPU ms | under 30 | >50 ms | W / load / busiest |
|---|---|---|---|---|---|
| ga0 one at a time | 35.4 / 35.3 / 35.0 (gt1: 34.4 / 34.7) | 547 / 534 / 551 | 22.2 / 23.0 / 24.6 | 0 / 4 / 1 | 104-105 / 58-60 / 74 |
| ga1 apart | 34.6 (first drive) / 34.9 / 35.1 (gt1: 33.8) | 547 / 547 / 542 | 24.2 / 23.3 / 21.4 | 4 / 2 / 3 (gt1: 9) | 103-104 / 58-59 / 74-75 |
- Under the gate: asleep **2.89 -> 0.93 ms** a frame (15.9 -> 6.0 sleeps, what is left are waits for the same table), running **6.62 -> 4.49 ms**. Profile: `try_lock` -1.19, the hook -0.31. No nested wait ran out, no errors.
- fps the same within the noise, slow frames not better (perhaps worse: 4 / 2 / 3 / 9 against 0 / 4 / 1 / 2 / 0). Translators' waits as before but `HeapPassGate::turn` +10% (one drive). Joins the test stack; off by default until more drives and a picture check.
- **Next: the 16 `dstorage` threads sleep ~130 times a frame, ~4.5 ms, in `RwLock::write_contended` of one lock.**
- That lock is the one over all mip handles, in `mips::landed`: each ended storage request took it to note its bytes. `LARP_MIPS_LAND_APART=1` (off by default): noted in the buffer, only the request that ends a buffer takes the handles' lock. 130 mips tests pass both ways. Exe `larp-134-v7ml.exe` 88368B0A (quick); drives ml1 (deep traces) and ml2x (profiled): ml0 / ml1, both with tables apart.

### 12/25 10:00: ml1 / ml2x, landed pieces counted in the buffer (v7ml 88368B0A, 720p, 2.3 GHz, tables apart in both)
- ml0 35.3 / 35.2 / 35.0 fps, 540 / 536 / 542 CPU ms, under 30 22.3 / 23.3 / 23.4%, over 50 ms 1 / 0 / 4; ml1 34.8 / 34.7 / 35.4, 550 / 561 / 540, 24.7 / 25.1 / 21.8%, 5 / 8 / 4; all 104 W, 58-60%, 74-75%. Deep traces: ml0 33.4 / 34.2, ml1 34.8.
- **It did little: sleeps under `mips::landed` 94 -> 82 a frame, 4.2 -> 3.7 ms.** I had assumed most requests bring part of a buffer; most bring all of it and need the handles anyway. Slow frames more in the profiled drives (5 / 8 / 4 against 1 / 0 / 4), fewer in the traced one: open.
- The sleeps: p50 24 us, p90 103, p99 306, with 2-3 others asleep; the lock is held for microseconds. `LARP_MIPS_SPIN_US=30` (0 by default) looks for it first. Exe `larp-134-v7ms.exe` 211CA121; drives ms1 (traced), ms2x (6 each way, plain): ms0 none of the three lock changes, ms1 all of them.

### 12/25 10:39: ms1 / ms2x, all three lock changes together against none (v7ms 211CA121, 720p, 2.3 GHz, plain drives, 6 each after a first one thrown away)
| Setup | fps | CPU ms | under 30 | >50 ms | W / load / busiest |
|---|---|---|---|---|---|
| ms0 none | 35.3 / 35.4 / 35.5 / 35.4 / 35.5 / 34.8 | 549 / 543 / 543 / 546 / 542 / 545 | 22.5 / 21.1 / 19.3 / 22.5 / 19.3 / 27.5 | 2 / 3 / 2 / 2 / 2 / 15 | 104-105 / 59 / 73-75 |
| **ms1 all three** | **35.9 / 35.9 / 35.2 / 36.0 / 35.9 / 35.5** | **536 / 533 / 534 / 535 / 529 / 552** | 18.5 / 18.8 / 25.5 / 17.9 / 18.5 / 19.7 | 1 / 2 / 8 / 0 / 1 / 5 | 104 / 58-59 / 73-77 |
- **+0.4 fps, -8 ms of CPU (-1.5%), under 30 fps 22.0 -> 19.8%, slow frames 4.3 -> 2.8 a drive: the slow frames of the smaller batches were chance.**
- Deep traces: sleeps under `mips::landed` 96.5 -> 51.6 a frame (4.9 -> 2.5 ms), under the global table gate 17.1 -> 6.5 (3.2 -> 1.0 ms).
- (Exit 255 of the batch: `Select-Object -First` ended the last reader; all drives were whole.) Left before default on: pictures by day and night (pic3).
- pic3 (long drive, all three on): 17 moments by day and night and 17 bursts of 6: nothing missing, no flash by eye or by comparing neighbours. **On by default now** (`=0` turns each off).

### 12/25 morning: play build switched to v7su (user's OK; standing: always the latest)
- `manual.ps1` default is now `larp-134-v7su.exe` C447C333 (before: v7st 71C423FC), with the SSD store on (20 GB cap), 2 GB inflate cache, 6 GB large heaps, carriers. Old script: `@WORK@/old\manual-20261225-before-v7su.ps1`; exe archived there too. New: `-Log info` on manual.ps1, and `bin\warm.ps1` (starts the play build, waits at the menu until its shaders are compiled, closes it; no key, no save loaded).
- Next: full build v7sv (698c9c2b, the three lock changes by default) replaces it once tested.
- Warm-up of v7su by `warm.ps1`: every stored shader found (106,637 hits, 0 misses), menu reached and compiled in under a minute, closed. (First try failed: the new option was named `-Log`, which clashed with the script's own `$log`; it is `-LogLevel`.)

### 12/25 11:30: locks and sleeps over the whole code; the video about vodka's end
- **Sleeps in trace ms1-2-ms1: 2,649 a frame.** 177 for locks of ours, at 163 places (p50 17 us, p90 80, 6.9 ms in all). 960 at one place of the title: its job workers' semaphore (title+0x221c3c2, worker loop 0x221c1f0, pop 0x4d9d9f0, push 0x4da41a0, wake 0x4da4240): idle until woken p50 41 us, woken until running p50 6 us; eight workers idle about 7/8 of the time together. The title wakes one worker for each 16 of outstanding job WEIGHT (not jobs), less those running.
- New switches, all off by default (v7/stack fc294f53, 63d8b37b): `LARP_LOCK_SPIN_US` (`larp_core::sync`: every Mutex/RwLock of larp-gpu, larp-hle and the app looks before sleeping), `LARP_JOB_LOOK_US` (one idle title worker a queue goes on looking), `LARP_JOB_SHARE` (weight for one worker more; 16 the title's). Exe `larp-134-v7jw.exe` 6072B4B0 (quick). Tests with a 30 us look and without: only the 7 known failures. Drives jw1x running: jw0 / jwl locks / jwj look 50 us / jwJ2 look 1 ms / jws share 4 / jwa all.
- Full build **v7sv 4012832E** (698c9c2b: the three lock changes of the night by default), 0 WHEA, archived in @WORK@/old; not driven yet.
- Video youtube.com/watch?v=pNjXU-KZykE (vodka closed 12/24): Clancy's freeze fix = workers napping 1 ms in a queue instead of being woken. Ours: `HeapPassGate::turn` and the table gate already wake; the title's `Sleep(1)`s at 0x1e951bb / 0x43ae2ad are a clocked loop, meant. Black reflections (#291) are in the raw reflections for DLSS RR; `energy.rs` is not in our tree. #299 (Ubfe): our fold only takes width and offset under 32, so it is not hit. #262 (`fed_srv_padded`): not in our tree, to look at. PR #315 of vodka-legacy: CPU part is for the no-mesh path; `x & 31` fold for Wave64 changes shaders (next shader batch).

### 12/25 11:40: fixes of the other projects (second video, BWEHQWaaPcE; read through git.gtahub.st's API, nothing downloaded to run)
Waits / CPU:
- **Clancy 032c9cd1, `queue_put.rs`:** the title's put into a queue (title+0x2425D0) opens places in order with `lock cmpxchg [rsi+14h]` at 0x2426C3 and NO pause: whoever waits burns its core. Theirs spins 64, yields 16, then sleeps in WaitOnAddress until the one ahead opens (their 1 ms sleeps were the freezes of the first video). Not in our tree: measure how much we burn there (samples at 0x2426c3..0x2426cd), then port.
- `LARP_JOIN_WAKE` is in our tree, OFF, never measured by us: wakes sleeping job workers when the main thread joins a job graph that is not done. Same scheduler as `LARP_JOB_LOOK_US`. Vlarperz3n 01933835 has it on, with `LARP_NATIVE_TITLE_JOBS` (four title functions in AVX2: key lookup, sphere culling, bucket clearing, job dependants).
- vodka-continued: 7f51f334 pager, 975d9130 heaps' waiters woken, 4e882ee0 / 7b84270b mips, 733b59a7: small, to read. larpcity 0c169d47, 853b081c, 7d95ea11: CPU, to read.
Pictures:
- #262 (8a43c162) padded promoted views read from game memory that may hold the next frame; fb938531 views after a cut; e9ee79e5 12-byte views read zeros: correctness, none in our tree by name.
- Vlarperz3n f8b7bbe9: AMD fast-math flags 0x19 for 0x1f (no nnan/ninf) "to prevent shadow-light flickering". Ours emits 0x1f outside a strict cone. **Changes every shader: full recompile.**
- Clancy turned its loop-exit lanes, LICM and AMD legacy-mul-by-min off for shadows that move with the camera. Local shadow atlas byte layout (1cb4c2fa, vodka-continued fce3f097): only with RT local shadows at Medium or higher.
- Shimmer in rain (user): no drive of ours has rain; needs a standing capture in rain first.

### 12/25 12:00: jw1x, locks and title job workers one by one (v7jw 6072B4B0, 720p, 2.3 GHz, 3 drives each, first one thrown away)
| Setup | fps | CPU ms | under 30 | >50 ms | max | W / load / busiest |
|---|---|---|---|---|---|---|
| jw0 | 35.1 / 35.4 / 35.5 | 550 / 542 / 534 | 23.7 / 26.9 / 18.7 | 5 / 4 / 2 | 60 | 104-106 / 58-62 / 73-74 |
| **jwl locks look 30 us** | **35.8 / 35.9 / 35.9** | **539 / 537 / 534** | 18.9 / 19.0 / 17.3 | 3 / 0 / 2 | 55 | 104-105 / 58-60 / 75-76 |
| jwj a job worker looks 50 us | 35.9 / 36.1 / 35.6 | 538 / 546 / 556 | 19.8 / 18.6 / 19.6 | 3 / 2 / 7 | **144 / 162 / 141** | 105 / 59-61 / 74-76 |
| jwJ2 looks 1 ms | 35.1 / 35.6 / 35.5 | 590 / 567 / 566 | 24.5 / 22.4 / 20.5 | 1 / 3 / 3 | 60 | 105-107 / 62-64 / 78-83 |
| jws job share 4 | 34.3 / 34.8 / 35.1 | 551 / 557 / 537 | 26.9 / 24.5 / 22.7 | 4 / 1 / 2 | 55 | 105 / 58-60 / 72-74 |
| jwa all three | 35.7 / 35.4 / 35.1 | 550 / 558 / 551 | 21.0 / 21.7 / 21.2 | 3 / 1 / 8 | 418 | 104-106 / 59-60 / 75 |
- **Locks: kept, on by default from v7nq on.** Share 4 slower: closed unless a trace says otherwise.
- jwj's long frame, some 41 s in each time, has the render thread standing in its own preparation or in Present. Suspected: the look also took jobs of the queue behind (+0x30), long ones, while the worker counted as running for its own. Changed in v7nq; not proven until driven.
- Title's queue put (0x2426c3) burns 0.02 ms a frame on average in ms1-2-ms1: ported (`LARP_QUEUE_PUT_WAKE`, off) for the rare long wait, not for the average.
- v7nq 0BEF56D0: also vodka pulls 262 / 90 / 259 (buffer views). Drives nq1x: jwl (without them) / nq0 / nqj / nqw join wake / nqa.

### 12/25 12:40: nq1x (v7nq 0BEF56D0, 720p, 2.3 GHz, 3 drives each, first thrown away)
| Setup | fps | CPU ms | under 30 | >50 ms | max | W / load / busiest |
|---|---|---|---|---|---|---|
| nq0 locks 30 us + three buffer fixes | 35.7 / 35.6 / 35.9 | 534 / 534 / 540 | 20.0 / 19.5 / 17.9 | 2 / 2 / 2 | 237 / 76 / 52 | 104-105 / 58-59 / 74-75 |
| jwl the same without the fixes (v7jw) | 35.6 / 35.8 / 35.5 | 544 / 538 / 539 | 21.8 / 20.3 / 20.5 | 5 / 2 / 6 | 60 | 104-105 / 59-60 / 74-76 |
| nqj + job look 50 us, own queue only | 35.5 / 35.0 / 36.4 | 547 / 564 / 535 | 20.4 / 25.7 / 17.3 | 6 / 12 / 1 | **138 / 151** / 50 | 104-105 / 59-60 / 74-75 |
| nqw + LARP_JOIN_WAKE=1 | 35.5 / 35.8 / 35.3 | 540 / 546 / 541 | 18.8 / 19.1 / 22.0 | 2 / 4 / 6 | 59 | 104-105 / 59 / 74-76 |
| nqa all (job look, join wake, queue turns) | 36.0 / 36.0 / 36.1 | 546 / 553 / 552 | 19.5 / 18.5 / 18.3 | 2 / 4 / 1 | 91 / 80 / 53 | 105 / 60 / 75-77 |
- The buffer fixes cost nothing measurable.
- **The "queue behind" explanation of the job look's long frame is wrong or not enough: it is still there in two of three.** Timed from the flight's start it comes at 0.73-0.82 s in five of six drives (once at 4.8 s): when the car starts moving. Our traces began 14 s into the flight. `trace_at_start.ps1` covers it.
- nq0 had one 231 ms frame at 25.9 s, nqa 81 ms at the same place: to be looked at.
- User: a 1 ms look should cost power and give better lows. jwJ2 tested it with the queue-behind behaviour; retested as nqm, untraced lk2 and traced lk1. Tool for lows: `victory-cache\scripts\lows.py <tag>`.

### 12/25 13:40: what the long frames are (tools `long_frames.py`, `freeze_window.py`, `lows.py`)
- **1 ms job look, own queue only (lk2, first drive thrown away):** nqm 35.8 / 35.9 / 35.7 fps, CPU 562 / 560 / 565 ms, busiest 80 / 78 / 82%, against nq0 35.8 / 35.5 / 35.6, 543 / 536 / 538 ms, 77 / 75 / 75%. Over 50 ms 1 / 5 / 2 against 1 / 7 / 1. 1% low 22.3 / 21.5 / 21.3 against 22.7 / 17.7 / 20.6. No fps gain, 24 ms more CPU, 0-1 W more. Off.
- **The start freeze is not the job look's:** lk2-5-nq0 has 120 ms there without it, sg1's three nqj drives have none. Withdrawn.
- Over 39 drives, frames over 50 ms (two presents added): 133 of 244 lie in the drive's first 2 s, 24 at 13 s, then 32, 20, 27 s: places on the road, not chance.
- Eleven of today's freezes over 75 ms have the card idle 45-196 ms (normal 1.8 a present).
- **sg1-1, 85 ms, cause seen:** `larp-upload-heaps` in CreateHeap (128 MB, `heaps.rs` HEAP) > MakeResident, 43 ms; all eight `larp-list` threads 31-36 ms on Windows' lock (VIDMM_RECYCLE_HEAP_MGR::Allocate) making buffers of their own (`take_chunk` > CreateCommittedResource).
- lk1-2, 123 ms: CPU and card both nearly idle for 55 ms, XeFG's presenter waits for the card; a game thread in `heaps::grow` and `larp-release` freeing memory just before. Cause not proven.
- Rest of the 49-60 ms ones: mixed. More list work (60, 57), title jobs (53, 50, 50), texture copies in the submission (55, 54), XeFG's presenter waiting (59, 52, 50), DirectStorage reads (55).
- The bench's overlay (virage.dll) writes its file on the title's and presenter's threads: holds of 3-9 ms, test only.
- First long_frames table (110 long ones) had wrong frame ends, not to be used; now from the exe's own log, 78-87% on a present call against 8% by chance.

### 12/25 13:55: the 348 ms freeze explained (sg2, deep stacks)
- **sg2-1-nq0: larp-upload-heaps in CreateHeap (128 MB) > MakeResident, 334 ms in one call, started 17.853 s; frame of 348 ms at 17.85 s.** Behind Windows' lock (VIDMM_RECYCLE_HEAP_MGR::Allocate): larp-submit-ahead 303 ms, a title thread 295, larp-list-5 288. sg2-2-nq0 made no such heap and has no frame over 48 ms.
- Same thread and lock as sg1-1's 85 ms. The other freezes of the day are not proven to be this one.
- Also made mid-drive, 20 s traces: ray tracing's structure buffers (`rt::committed`, title thread) 129-149 waits, 145-163 ms, longest 5.6; relay freeing (`host::bury`) 193-201 waits, 67-79 ms; list workers' scratch 49-52 waits, 35-39 ms. Next.
- `LARP_UPLOAD_READY_MB` (off): that many made at the menu and kept. v7up 052795C3, drives up1x: up0 / up5 (512 MB).
- nqd (makers' log) printed nothing.

### 12/25 14:20: up1x, upload heaps made ready at the menu (v7up 052795C3, 720p, 2.3 GHz)
| Setup | drives | fps | CPU ms | under 30 | >50 ms | freezes over 70 ms in the drive | W / load / busiest |
|---|---|---|---|---|---|---|---|
| up0 without | 9 (one the throwaway) | 35.7 | 540 | 20.0 | 2.4 | **2: 119 ms at 0.8 s, 153 ms at 5.3 s** | 104-105 / 58-60 / 75-77 |
| up5 512 MB ready | 7 | 35.5 | 544 | 20.8 | 3.1 | **0** | 104 / 58-59 / 73-76 |
- **Each freeze has its upload heap in the log: 119 ms and 119 ms (up1x-5), 138 ms and 153 ms (up1x-9).** A third slow one (117 ms, up1x-2) fell before the measured drive. up5 made none after the menu, where the four take 112-128 ms once.
- 0 of 7 against 2 of 9 alone would prove little; the log's match does. 0.2 fps and 4 ms are within what drives differ.
- up1x-3-up5 did not start: `script_camera_not_created`, the bench's own, seen in bh2-3, qk1-6 and ml2x-7 before the change.
- **On by default** (`LARP_UPLOAD_READY_MB=0` off). Costs 512 MB of RAM at the menu, not when memory is short.

### 12/25 15:00: v7uq 185F1714 (8e8721ee, PGO fat LTO, 13 min, 0 WHEA) against the play build v7su (play settings, 720p, 2.3 GHz)
| Setup | fps | CPU ms | under 30 | >50 ms | 1% low | 0.1% low | W / load / busiest |
|---|---|---|---|---|---|---|---|
| uq1 (4) | 37.3 / 37.2 / 37.0 / 37.2 | 482 / 489 / 498 / 489 | 11.3 / 10.2 / 11.8 / 10.0 | 1 / 3 / 1 / 2 | 21.5 / 22.4 / 22.2 / 22.7 | 16.2 / 17.0 / 19.6 / 16.7 | 103 / 55-57 / 77 |
| su1 play (4) | 37.1 / 36.8 / 36.6 / 36.8 | 498 / 499 / 501 / 494 | 11.9 / 12.6 / 12.6 / 12.2 | 1 / 3 / 1 / 1 (106 ms once) | 22.5 / 21.3 / 22.7 / 21.0 | 19.8 / 18.4 / 19.4 / 12.0 | 103-104 / 56-57 / 76-77 |
| uqr + LARP_RT_SLAB_HEAPS=0 (4) | 37.1 / 37.6 / 37.1 / 37.4 | 494 / 482 / 488 / 482 | 10.4 / 9.3 / 11.2 / 10.5 | 2 / 2 / 2 / 1 | 23.1 / 23.1 / 22.8 / 23.6 | 18.4 / 18.8 / 19.1 / 20.2 | 102-104 / 55-56 / 76-77 |
- **uq1x-1 (first, thrown away): 572 ms freeze, upload heap of 575 ms, with 512 MB ready.** The play settings need a fifth heap in the drive (21, 23 ms in uq1x-10 and -3). 512 MB was measured with the lighter bench settings: not enough. Now 1024 MB, a sixteenth of the free memory at most, every later one logged. v7uq is not made the play build.
- v7ur: the same with that. Drives ur1x: ur1 / su1 / urr; pictures pic4 (long drive, urr and su1).

### 12/25 15:15: what the slower frames (32-48 ms) wait for (sg2 traces, v7nq, lighter bench settings, start of the drive)
- Chain of work behind each present: sg2-1 311 frames, mean 35.3 ms: 23.4 work, 11.9 waiting; sg2-2 293 frames, 35.4: 25.7 / 9.8. Handed from thread to thread 35 / 44 times a frame. Woken but without a core: 0.3 ms.
- Work: title job threads 10.3 / 13.0, larp-list 5.8 / 5.5, XeFG's presenter 3.4, larp-submit-ahead 2.1, title main 0.9.
- **Waiting: 9.5 / 7.2 ms of it in XeFG's presenter:** 5.0 / 3.9 on an event the system sets (libxess_fg fef33, the card's most likely), 4.4 / 3.3 in its own pacing sleep (NtDelayExecution, median 10.5 ms, most 13).
- **The title's present thread is held inside XeFG's present (`Host::present` > libxess_fg 2900ca6) until the presenter is done with the frame before: 4.9 ms a frame, in 2 of 3 frames, median 6.6, longest 27 (sg2-2).**
- To try, behind a switch: our own thread hands frames to XeFG, one frame at most waiting there, so that the title's thread goes on. Open: latency, order, the back buffer asked for early, and what is left once the card is the limit (card busy 12.1 of 13.9 ms a present over the day's drives).

### 12/25 15:25: the frame generator's hold: already dealt with in the play build, not in the bench
- **`manual.ps1` plays with `LARP_XEFG_PRESENT_THREAD=1` and `LARP_XEFG_SMOOTH_MS=12` (EvenPictures 1). The bench settings (nq0, su1, ur1 and the rest) have neither.** So the 4.9 ms hold measured in sg2 is the bench's, and every A/B of these days was driven without the beat the owner plays with. The comparisons stand among themselves; what they say of play needs the play settings.
- Measured before: own thread alone 34.6 against 35.4 fps (12/23, V7d, no PGO); `LARP_PRESENT_AHEAD` 37.6 against 37.5, the game's thread waiting 0.1 ms in place of 13-15; without frame generation 37.9.
- To repeat on v7ur at 2.3 GHz, with traces: `victory-cache\scripts\holder.ps1` (fh1: urr / urt / urp four each; fh2 traced).

### 12/25 15:30: play settings against the bench's (manual.ps1, bench-virage.ps1 + ur1), what really differs
- Play only: `XEFG_PRESENT_THREAD=1`, `XEFG_SMOOTH_MS=12`; `DSTORAGE_SHIELD` and `DSTORAGE_BARRIER_PRIO` on (engine default; the bench says 0); `D3D12_DRED=hw` (bench 0); overlay on (bench 0).
- Bench only: virage and its file writes on the frame threads (holds of 3-9 ms), hitch log over 32 ms, log at info; no turbo (2.30 GHz) while the drives run.
- The rest is the engine's default said aloud.
- New settings **ps1** (v7su), **pu1** (v7ur), **pur** (v7ur + `LARP_RT_SLAB_HEAPS=0`): the bench with the play settings. **From now on: find causes with the bench's settings, decide the play build with these, long frames first.** fh1: ps1 / pur four each, urr / urt three; fh2 traced.
- 12/25 15:45, v7ur 48390A7F (9ebf3d88, 12 min, 0 WHEA): nine drives, 8 upload heaps made at the menu in 226-332 ms, **none after**. Next batch cut from 18 drives to 6 (user: runs are the bottleneck).

### 12/25 15:42: ur1x, v7ur 48390A7F against v7su (bench with play-like settings, no even beat, 720p, 2.3 GHz, first drive thrown away)
| Setup | drives | fps | CPU ms | under 30 | 1% low | 0.1% low | >50 ms | max | W / load / busiest |
|---|---|---|---|---|---|---|---|---|---|
| su1 play build | 3 | 37.0 | 500 | 11.2 | 22.5 | 19.0 | 0.3 | 53 | 103 / 57 / 77 |
| ur1 v7ur | 5 | 36.9 | 494 | 12.2 | 22.4 | 18.2 | 1.4 | 57 | 103 / 56 / 76 |
| **urr v7ur + `LARP_RT_SLAB_HEAPS=0`** | 4 | **37.4** | **482** | 10.4 | **23.2** | 19.4 | 0.8 | 53 | 104 / 56 / 76 |
- v7ur alone: 1% less CPU, else no gain over v7su in these drives. No freeze in any of the 12.
- **Ray tracing's own buffers in our heaps: better a second time** (uq1x 23.2 against 22.2, here 23.2 against 22.4 for the 1% low; CPU 487 against 490, 482 against 494). To be the default once video memory is compared and the pictures are clean.
- 12/25 15:52 correction: `D3D12_DRED` and the overlay are off in play too (commented out in manual.ps1). ps1 / pu1 / pur set right before their first drive.
- pic4 (long drive, urr against su1, 24 moments by day and night, 24 bursts of 6 each): nothing missing by eye; strongest there-and-back jumps (s130, s154) are signs passing the camera. s154's bright area under the highway is floodlit (pole in view), not photographed in su1. Moments not at the same place in the two drives. No rain.
- User plays at 17:00 on the newest build (12/25). Before it: fh1 / fh2 (play settings), switch manual.ps1 to v7ur + LARP_RT_SLAB_HEAPS=0, warm.ps1. While they play: offline work at idle priority only, no drives.
- 12/25 15:55: fh1 (all five) runs with the overlay and DRED on: taking the lines out of ps1 / pur left bench-virage.ps1's own (overlay 1, DRED hw). Same for both builds: compare them with each other, not with earlier drives. Set to 0 from fh2 on. Seen by the owner.

### 12/25 16:04: fh1, play settings (own present thread, 12 ms beat, 720p, 2.3 GHz; overlay and DRED on in all five)
| Setup | drives | fps | CPU ms | under 30 | 1% low | 0.1% low | max | W / load / busiest |
|---|---|---|---|---|---|---|---|---|
| ps1 play build v7su | 2 | 36.6 | 509 | 4.2 | 25.0 | 21.2 | 52 | 104 / 58 / 76 |
| pur v7ur + RT_SLAB_HEAPS=0 | 2 | 36.6 | 500 | 4.5 | 24.6 (first), second spoiled by the freeze below | 20.1 | 49 | 104 / 56 / 76 |
- With the play settings the two are the same within what two drives can show. The bench settings' 1% low gain did not show here.
- **fh1-4-pur: one 797 ms freeze 8.6 s before the measured part**, world already up, the title's thread held in the present (present_ms 789.9), no upload heap made, no error. Cause not known. Same kind before with an older build: fb1-12-ps0 672 ms, present 655.7. 12 freezes over 300 ms after the teleport in the last 230 drives, of several kinds (present, thin wait, prep).
- manual.ps1 now plays v7ur 48390A7F + `LARP_RT_SLAB_HEAPS=0`, for the upload reserve; heaps lines logged in play. Way back: `@WORK@/old\manual-20261225-before-v7ur.ps1` or `-Exe larp-134-v7su.exe`.
- fh2-1-pur failed (exit 10, camera_not_on_route, the tool's known fault; no crash logged), its trace is useless. Repeated as fh3-1-pur. Warmed v7ur through manual.ps1 at 16:04, save files unchanged.

### 12/25 16:13: fh3-1-pur, first good trace with the play settings: the chain is another one than with the bench's
- 322 frames over 32 ms in 24 s (mean 36.4 traced). On the chain behind them: **larp-list 20.0 ms**, game threads 8.5, larp-submit-ahead 4.2. The frame generator is not on it. With the bench settings (sg2) it was game job threads 10-13, larp-list 5.5, XeFG's presenter 8.5 waiting.
- List work of all workers: 160 ms a frame, on 8 workers. While a list worker is the chain all 8 run 63% of that time; over the whole frame all 8 run 41%, none 30%: it comes in a burst. Longest uninterrupted piece of one worker, median: 18.9 ms.
- Not much sets the long frames apart from the normal ones (+2.7 ms, spread over all three).
- `LARP_THIN_THREADS` 6 / 9 / 10 / 12 were all judged with the bench settings (no gain). Again with the play settings: **pwc** = pur + 12 (lw1: pur / pwc, two each after a throw-away; lw2: pwc traced). New tool `victory-cache\scripts\chain_lists.py`.

### 12/25 16:28: lw1 / lw2, 12 list workers against 8, play settings, v7ur, 720p, 2.3 GHz (overlay and DRED off)
| Setup | drives | fps (flight) | CPU ms | under 30 | 1% low | 0.1% low | >50 ms | W / load / busiest |
|---|---|---|---|---|---|---|---|---|
| pur, 8 workers | 2 (+1 first) | 36.8 | 496 | 4.9 | 23.5, 23.5 | 18.3, 17.7 | 2 | 104 / 56 / 76 |
| **pwc, `LARP_THIN_THREADS=12`** | 2 | 36.9 | 514 | 3.0 | **25.3, 26.4** | **20.7, 23.9** | 0.5 | 104 / 58 / 76 |
- The other three play-settings drives with 8 workers (fh1) had 1% lows of 24.6-25.1: two drives of 12 are above all five, by little against those.
- Traced (lw2 against fh3, one drive each): list work on the chain 22.3 -> 17.7 ms, game threads 8.5 -> 11.1; all workers' work 160 -> 173 ms a frame. Shorter there, half of it comes back in the game's jobs.
- **On in manual.ps1** (backup `@WORK@/old\manual-20261225-before-12-list-workers.ps1`). Not measured with turbo, where 145 W is the cap.
- What the list work is (fh3, `list_cost.py`): our own code 77%, AMD's driver 16%, D3D12 3%. Inclusive: `bind` 78%, of it `stage_lists` 27% (`stand` 21.5%), `promoted_table_view_slot` 11.5%, `promoted_bundle_slot` 10%.
- In work, not built: `LARP_TABLE_REPEATS=1` counts how many table fills repeat (tablefill/repeats.rs).

### 12/25 16:38: the game's table fill, taken apart (`4d9efd0`, descriptor_table_fill; fh3 trace, play settings)
- Sixth hottest function of the title by its own time: 61 ms a second itself, 140 with what it calls (~3.8 ms a frame). For each entry: object -> its fixed 32-byte record -> copy into the table. Own time: 40 of 61 ms on loading the record (cold memory).
- What it calls: `4d9f1f0`, for each piece of small per-draw data: transient memory, copy (mostly 128 bytes), then a new view through the device's 0x230 = our `create_placed_srv`.
- **`create_placed_srv` from all callers: 216 ms a second, ~5.8 ms CPU a frame**; `shape_lookup` 57, itself 29, `write_words_in_table` 26, `words_for_placed_normalized` 23, `stage::carry` 24.
- **tr1 (`LARP_TABLE_REPEATS=1`, larp-134-v7tr.exe 9DA1B703, quick build, one drive): of ~110,000 entries filled a frame 86-88% are in tables whose contents were not seen in the 60 frames before; without their constant buffers the same (82-84%).** Whole tables kept by contents from frame to frame: not worth building. Reuse has to go by entry.
- Repos of the two videos, by comparing lines: glass flicker gate (#5123), rain fix (#4407), AVX2 shadow scan (#4683), the three buffer fixes: all in our tree. Missing: `FAST_FP_SAFE` on AMD (new shaders), lamp shadow atlas (Medium and above only), reflections at full size (GI High), three native title functions: `47dc0` 28.6, `54c03e0` 17.8, `55ae100` 4 ms a second = 1.4 ms a frame at most.

### 12/25 17:04: first piece of the path game -> table: `LARP_KNOWN_SRV` (on by default from this commit; not in the play build)
- `create_placed_srv` for buffers: the kind's number found by comparing 18 fields of the descriptions with those the thread kept (`descriptor/known.rs`), no shape hash, no copies. Same words as the whole way in 200,000 random cases. **65 -> 17 ns a view.**
- Guess that wide loads behind narrow stores were the cost: not confirmed (single loads alone changed nothing, 34.6 ns); it was how the compiler laid out the closures (pointers to pointers, a call). Seen in the disassembly.
- In the game (larp-134-v7kn.exe 5A386E93, quick build, one traced drive each): **7.26 -> 5.60 ms CPU a frame** for `create_placed_srv` with all it calls. Whole frame: 588 against 589 ms, 34.1 / 33.9 fps, busiest 76%: too small to see there in single drives.
- `keep` was still 20+ ms a second: 64 kinds too few; 256 now (not driven yet). larp-gpu tests: 2835 pass, the 6 known failures.
- Next in the same part: `write_words_in_table` 26 ms a second (counts of writers), the function's own 37, `shader_slot` 7. Then the list side: `stand` 21.5%, `promoted_table_view_slot` 11.5%, `promoted_bundle_slot` 10% of 160 ms a frame.

### 12/25 17:26: list workers, second piece (committed, not driven)
- fh3 trace, list workers, ms a frame (traced; more than without): `bind` 103, itself 19; `stage_lists` 36, of it `stand` 28 (itself 12, `list_entry` 11); `promoted_bundle_slot` 13.6; `promoted_table_view_slot` 15.2, **itself 9.5**.
- Instructions (rm1-1-tb0, v7st, 12/24; 3.24 ms a frame there): no hot spot; pushes, spills and the 0x2b8 frame of a function of 16 arguments, before a look-up that mostly finds.
- Now the look-up stands in front, in the caller (`promoted_table_view_slot`, `list_entry`; the rest in `_new`). larp-gpu tests: only the 6 known failures.
- To drive after the owner's session: kn1 against a build with this.
- **User plays v7ur 48390A7F since 17:25** (log v7-manual-20261225-172535). No builds meanwhile.

### 12/25 17:35: entries no stage reads, looked at again on paper (no build, the owner plays)
- Of ~97,500 entries a frame 19,300 are read by nobody, but 7,700 of those are carried over at no cost. Left: 4,200 staged or null, 4,900 named by place, 2,300 constants = ~11,500. At some 60 ns each (a guess, not measured) ~0.7 ms of CPU a frame, against a list that must be written anew when a later stage does read one. The rejection of 12/20 (cpu6) stands for now; not next.
- Next to look at, when the PC is free: `State::bind` itself, 19 ms a frame in the traced drive, by instruction.

### 12/25 18:20: next drives prepared while the owner plays (nothing driven)
- Quick exe `larp-134-v7lf.exe` 3DAE71B4 (HEAD 841fcfaa: known SRV with 256 kinds + look-ups in front of the large functions + counter), symbols in `victory-cache\xperf\pdb-v7lf-3DAE71B4`.
- Settings in ab_interleave: `lf1` (compare with `kn1`, v7kn), `lfr` = lf1 + LARP_TABLE_REPEATS=1. Script parses. Backup `@WORK@/old\ab_interleave-20261225-before-v7lf.ps1`.
- lf1 against kn1 takes both changes since v7kn together (kinds 64 -> 256, front look-ups).
- User on v7ur, 18:15: "its actually a lot better in this version".
- Slow frames 18:09-18:10 (9, longest 206 ms) fell in a compile of mine on 6 threads: not to be counted against v7ur.
- After the session: larp-134-v6.exe must be back at 121B4579 (48390A7F while the game runs).

### 12/25 18:55: second batch while the owner plays (written, tested offline, nothing driven)
Quick exe `larp-134-v7mp2.exe` 6070C812 (symbols `victory-cache/xperf/pdb-v7mp2-6070C812`); settings **bt1** (all), **bt0** (those with a switch off), **btc** (counts only, not for speed). lf1/lfr are superseded.
- `0d92cc1a` title functions 47dc0 / 54c03e0 / 55ae100 (LARP_TITLE_CUTS 0x40000, 0x80000, 0x100000), same results as the title's code in 1.2 M / 100 k / 30 k random cases. Key in 256: 8.3 -> 6.5 ns, in 1 M: 16.6 -> 14.4; spheres 512 blocks at a time 4.1 -> 1.95 ns (none near), 4.7 -> 2.7 (3%), 4.5 -> 4.3 (21% and more); one block at a time is slower with hits, but the only large caller asks for many. Table emptied 7100 -> 1900 ns (8192 chains).
- `ca1af927` counts under LARP_CARD_TIMES: draws' stages found in the cache of promoted arguments, and what empties it. Old count (drive 113516Z): compute stages 0 found, 18 missed, ~1500 not taken a frame; draws never counted.
- `b3cc25c4` + next: `LARP_TABLE_READS_PLAIN` (on). Tables of the title's fill read without the stripes (4096 x 128 = 512 KB, twice L2). 103 -> 58 ns a table of eight. **The rejection of 12/20 (cpu5) rested on "32 KB, stays hot" and on fps alone: withdrawn.**
- Same commit: constants' snapshot statistics (one global lock + a hash set for every new snapshot, by every recording thread) only where their line is written.
- Shared (locked) writes in our exe: 16.8 of 191 ms a frame (v7st profile of 12/24, `locked.py`); the largest, unchanged.rs's counts, is gone since LARP_FORGET_QUIET. New tools: hot_code.py, entry_cost.py, groups.py, locked.py.
- Sound: Opus decode 11.5 ms CPU a frame in that profile, 6% of our own time.
- larp 00647311f (whole bind skipped when nothing was set): the title fills ~15,500 tables for ~8,600 binds, so seldom of use here; per stage instead, once btc has counted. 54abbad06 (a lock per block): ours has it, on. 8663920ec (views as root views): new shaders, GPU-side; later.

### 12/25 19:35: flicker of dented cars, four more pieces (nothing driven yet)
- **User's finding while playing 48390A7F (v7ur):** their dented car flickers at random between the dented shape and an older, less dented one, sometimes black; gone once repaired. So some frames draw outdated geometry.
- **Hole found:** LARP_HEAP_UNCHANGED (8e1d4ea5, on since 19faee25, 12/24) leaves out blocks of the large write-backs whose bytes are those last sent. What the card's own programs write in the fed heap did not forget those marks. Closed in ed705919 (`heapfeed::card_wrote`, after each submission's last drain). Logs once "the card wrote over bytes kept as sent" when it matters. **Not proved to be the cause.** Test: `manual.ps1 -SendAll` (LARP_HEAP_UNCHANGED, LARP_OBJECT_CHANGED, LARP_TRANSIENT_USED off). LARP_TRANSIENT_USED is the second suspect. Buffer objects leave their class when a shader writes them: not a suspect.
- Quick exe `larp-134-v7ca.exe` 4AC3D2B8 (symbols pdb-v7ca-4AC3D2B8); settings **ca1** (all), **ca0** (those with a switch off), **cac** (counts). bt1/bt0/btc superseded. 2838+ tests pass, the 6 known fail.
- LARP_CARD_HEAPS_AHEAD: 128 MB heaps of the card's memory on a thread of their own; the owner's log has them at 9-16 ms each on threads a frame waits for. LARP_HEAP_HELD_SET (idea: LarpCity LARP_H3_HELD_SET): up to ~1.5 ms CPU a frame. LARP_FEED_SHARDS=32 for small announcements: 1.6 of 2.0 ms a frame there were lock lines shared by some 30 threads over 8 shards.
- Went through 227 repo titles and LarpCity's list of options. Not needed here: skipped write-back loop (ours, on), global table locks per block (ours), Opus store (31% repeat, costs more than it saves), RT table by pages, barrier merging, mip copies (0.9 / 1.1 / 1.1 ms a frame in all).
- **Compiling while they play:** about 20 of the session's slow frames lie in the 18:44-18:50 test and build runs at idle priority on 6 threads. From now on the last core only.

### 12/25 20:20: the evening's pieces traced, two faults of mine found (720p, 2.3 GHz, bench settings, quick builds: for causes only)
- ca (ca1 all pieces, ca0 switches off, v7ca 4AC3D2B8): 33.5 / 34.8 against 33.5 / 31.2 fps. **Not a result:** the first drive was counted, quick builds, two drives each. The play build has 1% low 25.3 / 26.4 and 37.3 fps with its settings (lw1, pwc): that is what to beat, in the same sweep.
- **Traced (cat-1-ca1 against cat-2-ca0, new tools pack_compare.py, pack_under.py), CPU ms a second:** stand 472 -> 360, create_placed_srv with all it calls 271 -> 195, State::bind itself 880 -> 833. Plain table reads and known views work.
- LARP_HEAP_HELD_SET: pass_copies 15 -> 50 and 60 in a spec_extend, saves about 15: **a loss, off.** A copy comes or goes in most passes, so the set is made anew. Would need a set that may lag.
- LARP_FEED_SHARDS 32: heapfeed::written 312 -> 300, small.
- **The flicker fix of ed705919 undid LARP_HEAP_UNCHANGED:** 154 ms a second on the submitting thread, and 17 MB a frame sent in place of 4. Views of all that is left of the heap (160 million blocks a drive against 562 by views of 64 KB at most) forgot every mark. Now a view up to 1 MB counts whole, of a larger one 64 KB; only regions ever compared are looked at. Checked: 3.98 of 16.96 MB sent again (d631d9c4).
- **The game's log of a bench drive is in benchmarks/<run>/, not logs/bench-*.log** (that is the script's own output, UTF-16).
- LARP_SUBMIT_EARLY (idea: VIctory Bogdy 3.1.1): 0.47 parts, 0.02 ms ahead in its line at 720p: the card is hardly ever dry within a call. Off.
- LARP_CARD_HEAPS_AHEAD: 128 MB heaps now made on their own thread (15-31 ms each); the driver makes one heap at a time, so another thread's heap can still wait behind one. Kinds 4 and 5 (ray tracing's, 4 and 32 MB) still on frame threads, nearly all while loading.
- victory-bogdy 3.1.1 (Radicle zAcnoYcD..., from the same Vodka base): its V3.0 protections (two-phase slots, pager read hold, unsubmitted structures) are in our tree.
- Next: full build v7fe (2183368b) against pwc with the play settings, tag fe, then traced, tag fet.

### 12/25 20:50: v7fe 61C7260D (2183368b) against the play build v7ur, play settings, 720p, 2.3 GHz, first drive thrown away
| Setup | drives | fps | CPU ms | under 30 | 1% low | 0.1% low | max | W / load / busiest |
|---|---|---|---|---|---|---|---|---|
| pwc, v7ur (play build) | 2 | 37.8 / 37.8 | 495 / 502 | 3.1 / 3.0 | 24.5 / 24.6 | 20.4 / 19.5 | 46 / 58 | 104 / 56-58 / 75-76 |
| fe1, v7fe | 2 | 37.2 / 38.4 | 500 / 497 | 3.7 / 2.2 | 25.8 / 24.4 | 21.9 / 17.3 | 46 / 51 | 104 / 58 / 76-77 |
- The same within what two drives show. Traced (fet): stand with all it calls 1126 -> 1072 ms a second, create_placed_srv 232 -> 154, bind itself 779 -> 734. Kept; not the play build yet (pictures missing).

### 12/25 21:00: THE PROFILE NEVER REACHED OUR CODE IN THE FULL BUILDS
- The compiler's names hold a hash of the crate, and that hash depends on the folder the source lies in. The profile of 12/24 05:00 was made in `vodka077v5`, the full builds in `vodka077v5-build`: `larp_gpu` is fH741GHqp2k in the profile, htYGT2bcb3J / 76rhLOi3rSO in the builds. Checked in the libraries of 12/24 09:30, 12/25 10:57 and 20:24 (`victory-cache\scripts\pgo_names.py`). Names of local functions also hold the unit's name, so the number of units must be the same too. `-no-pgo-warn-mismatch` hid it.
- **From now on `victory-cache\scripts\pgo_full.ps1`:** training and final build from the same folder, source, target and settings, only RUSTFLAGS differ (checked: same metadata). It says how many functions got no counts.
- Any source change moves some names (a new impl block in draw.rs moved all of `State`), so the training belongs to the build: about 45 minutes in all.

### 12/25 21:10: what the frame looks like, traces fet-1-pwc and fet-2-fe1 (tools frame_shape.py, loop_chain.py, job_width.py, thin_moments.py, long_waits.py, pass_len.py)
- Threads running at once over a frame: 17-28 in the first half, 30 at its middle, 12-16 in the last third. List work comes as one burst from 14 to 64% of the frame; for 42% of the time no list worker runs.
- Walked back without stopping at frames, the chain of work is the title's own jobs (as found 12/24): of the sampled time ~87% title code, ~8% ours, flat. For 22% of the time at most 3 of its job threads run; the job seen most then (6d8da0) is sound decoding and holds nobody up.
- **Single freezes:** ray-tracing scratch over 32 MB (seen: 47.4 MB) was made and let go each time on a title thread: 4 in 16 s, 4-5 ms, once 22.6 ms; in the other trace a heap for ray tracing 14.5 ms: the frame of 53 ms. Written: `LARP_RT_BIG_SCRATCH` (on): two of 64 MB kept, made on a thread of their own.
- **The heap's pass:** once a frame, median 4.0 ms, p99 8.5, longest 10.3, at 21-50% of the frame; closing lists sleep on it at 35-55%. Two thirds are look-ups (`catch_up`). `LARP_HEAP_PASS_AHEAD=1` (12/23) began them only when the pass was needed. New: `=2` begins them with the frame's first list. Off until traced.

### 12/25 22:00: PGO builds stopped on the owner's order
- **No PGO work during development (user, second time).** The finding of 21:00 stays parked for the end; no PGO exe came of tonight. `pgo_full.ps1` is kept for then. The killed training drive left its exe in `larp-134-v6.exe` and turbo off: put back by hand (121B4579, boost mode 2), save compared with the 19:35 backup: the same.
- When a sweep is stopped in the middle: check `larp-134-v6.exe`, PERFBOOSTMODE and `larp-134-v6.exe.before-virage` every time.
- The six tests that always failed: brought in line with the code (65d9dcd7). 2851 pass, none fails. A failing test is news again.
- Thin LTO is the parallel kind; fat optimises on one thread and cannot be split in rustc. For the end: compare both.

## 2026-12-25 22:00-22:25 V7: work nobody uses, driver calls we can do without

- **Heap pass ahead (`LARP_HEAP_PASS_AHEAD=2`), one trace each, v7hp 58F9F229, tags hpt-1-hp0 / hpt-2-hp2:** pass 158 -> 52 ms a second, median 5.0 -> 1.3 ms, p99 9.7 -> 6.9; sleeps of 3 ms or more of list workers on the pass 943 -> none seen in the list. Nothing else dearer. On by default from the next build.
- **Two caches that find almost nothing, off by default (tag hst):** arguments of whole stages (`LARP_PROMOTED_STAGE_CACHE`, found 398 of 10,451 a frame): its own functions, ~110 ms a second, gone. Views by what they show (`LARP_VIEW_CACHE_HOST_KEY`, found 122 a frame): `raw_view` 117 -> 79 ms a second. fps/CPU of traced drives are not comparable with sweeps.
- **`LARP_OWN_VIEWS` (new, on; ownviews.rs):** raw buffer views (some 3,000 a frame) written without the D3D runtime. Radeon's CPU handle points to a record: address of the 32-byte hardware view, address of 32 more bytes (zeros), resource object, offset x 2. Offline probe on this PC: 40,000 of 40,000 views as predicted; 78 -> 6 ns a view (warm, turbo on). In game about 1 us each. Checked at start with 1,024 views in both sorts of heap, and at each buffer's first view in a list; any difference: the runtime makes them all. Descriptor copies: the driver's is as fast as ours (7.7 / 8.4 ns), not touched.
- **`LARP_DEFER_UNREAD` (new, on):** staged views and constants of transient tables that the stage does not name are left owed (the 12/20 idea, cpu6, judged by fps then). Not for programs that compute a place, nor replaced shaders.
- **`view_extent`:** walks the buffer table only for starts of buffers whose length is no multiple of 16 (36 ms a second before). **Constant buffer cache:** a mark per range, so ranges never put in are not taken out at every bind. **Ownership look-up:** one search answers the whole gap up to the next range.
- None of these five measured in the game yet. Tests: 2,853 passed (before the last three edits).
- **Largest driver cost found:** `ExecuteIndirect` 319 of 1,494 ms a second of driver and D3D time under our calls (~4,800 a frame, ~2 us each; direct draws ~0.75 us). Counter added under LARP_CARD_TIMES: how many have records only the title's processor writes. Tool: `pack_api.py`.
- Quick builds: `victory-cache\scripts\dev.sh test|build` (128 units, parallel front end, incremental, own folders; 85-89% CPU). Play builds unchanged: fat LTO, one unit, native. The shader identity is the same whatever the folder (98fd2ec9 in v7fe and v7hp, built in two folders).
- Setting names `hw1`/`hw2`: `hw1` was already taken by an old setting; the new ones are `hs1`/`hs2`.

## 2026-12-25 23:05 - V7 `v7/stack` b6c1c93d: empty mesh draws left out; card pulls of the graphics heap not yet running

All one traced drive each, 2.30 GHz, quick builds (never compare their fps with `pwc`; pwc = v7ur 48390A7F: 37.8 fps, 1% low 24.5, 495-502 ms, 104 W, GPU 118-121 W).

| label | what | fps | CPU ms/frame | CPU W | load | busiest | GPU W | 3D |
|---|---|---|---|---|---|---|---|---|
| met-1-me1 | v7me 6C34A0E9, all on | 35.1 | 549 | 106 | 62% | 76% | 118 | 81% |
| met-2-me0 | same exe, LARP_MESH_RECORDS=0 | 33.7 | 614 | 108 | 67% | 76% | 111 | 83% |
| met-3-pull1 | same exe, LARP_HEAP_PULL=1, which was refused: ran as me1 (a noise measure) | 34.8 | 553 | 106 | 63% | 76% | 112 | 80% |

- Records (odc, run 20261226T013816Z-ad1644c1): 5,821,193 mesh records of the title's CPU the same at the submission, 0 changed, 5,554,503 (95%) with no group. Other kinds: 11,610 of 601,338 changed: not left out.
- Trace me0 -> me1: `execute_indirect` 4265 -> 2954 ms/s, `State::bind` 4897 -> 3791, whole game 21,348 -> 20,107 ms/s with 4% more frames.
- The title cut at 555e800 was NOT in place in these drives (20 bytes displaced, the limit is 19). Fixed to 13 bytes, and one more at 6b210 (leaves by the title's own way 6b8d0): in the next exe, not driven yet.
- LARP_HEAP_PULL: refused with 80070057. The graphics heap is views of a section in a placeholder, and Windows opens one view at a time (probe `forge/kinds.cpp`: one view opens, a range over two is refused). Now opened view by view; not driven yet.
- odt-1-od1 (v7od): 33.9 fps, 607 ms, 107 W.

## 2026-12-25 23:35 - V7 `v7/stack`: the empty mesh-draw skip hides trees near the camera; off by default (corrects 23:05)

- User report: trees disappear when close to the camera. Three drives on a new track `fast-drive-short-day` (fast-drive-short at noon), `larp-134-v7me.exe` ED079715, watched by the owner:
  - A `me1` (skip on): trees go missing at the closest. B `me0` (`LARP_MESH_RECORDS=0`): there. C `pullo` (`LARP_HEAP_PULL=1`, skip off): there.
  - So the skip (`LARP_MESH_RECORDS`, ours and the title hooks 555e800 / 6b210) is at fault; the card pulls are not.
- Likely reason, not yet proven: records of near trees are filled by the card's shaders, and title memory still holds the 0 from before. The earlier check (none of 5.8 M other at the submission) compared title memory with title memory and could not see that.
- **All gains measured tonight with me1 / mep / pull1 / pull2 (614 -> 515-549 ms CPU a frame) include the broken skip and do not count.** The honest reference of these quick builds is `me0`: 33.7 fps, 614 ms, 108 W CPU, 111 W GPU.
- `LARP_MESH_RECORDS` is now off unless set to 1. New: `cardtruth.rs` (with `LARP_CARD_TIMES=1`) compares each record read in title memory with what the card holds; `heapfeed/cardlast.rs` keeps where the card wrote lately. The skip stays off until that finds no wrong record on several scenes.
- Pictures of distant trees: the owner sees poor detail at a distance in B and C. Being compared: play build at 720p and at 960p inside, same track.

## 2026-12-25 23:42 - V7: why the draw skip was wrong, measured on the card (`cardtruth`, larp-134-v7me.exe 6248E1AF, drive treeF1-1-mec, fast-drive-short-day)

- 6.29 M mesh records compared with the card's own copy. 5.91 M are 0 in title memory; **2.48 M of those (42%) have groups on the card** (25, 46, 35 ...). The card's shaders fill them; title memory never learns.
- All 2.48 M wrong ones lie where the card wrote lately (`heapfeed/cardlast.rs`), none outside. But only about 2,700 of the empty ones lie outside, 0.05%: a guarded skip is right and saves nothing. **The skip is closed on this evidence**, it stays off.
- None that was not empty in title memory was another on the card.
- User's eyes, same track: F (fix, 720p) trees there. High detail begins at about 50 m in B, C, D (play build v7ur 720p), E (v7ur 960p inside) and F: not from tonight's changes, and not moved by 720p -> 960p. The drive goes 50 m/s, so 50 m may be 1 s of late loading: being tested with a slow drive (G, 10 m/s) and `LARP_DRAW_SCALE=1.5` (H).

## 2026-12-25 23:45 - Distant trees: the title's own detail switch, not a fault of ours and not late loading

- Slow drive G (`fast-drive-slow-day`, 10 m/s, play build v7ur): the far trees are still the simple model, and change to the full one tree by tree at a fixed distance. So not late loading. 720p -> 960p inside does not move it either (user's eyes, D against E).
- `LARP_DRAW_SCALE=1.5` (title: world_lod 1 -> 1.5) moves it further out (user's eyes); the furthest trees are still simple.
- Cost, play build v7ur, fast-drive-short-day, 720p, 2.3 GHz, one drive each, D (1.0) against H (1.5): 36.7 -> 32.9 fps; under 30: 5.7 -> 26.0%; CPU 514 -> 592 ms a frame; CPU 105 / 105 W; load 60 -> 63%; busiest 76 -> 74%; GPU 116 -> 109 W, 3D 82 -> 79%.
- Kept at 1.0. Open: longer distance for trees alone. Also open: `settings.ini` has the old names `object_detail_distance`, `texture_distance_*`, which this source ignores (its names: `lod_scale`, `tex_lod_scale_*`); all are `default`, so nothing is lost today.
- Quick builds on this track: tree2-1-me0 (skip off) 35.6 fps, 577 ms, 106 W: the reference for the next batch here. tree1-1-me1 (skip on, wrong picture) 37.4 / 498 does not count.

## 2026-12-25 23:59 - The original Vodka 0.9.2 for comparison (user's question: did we introduce the poor far trees?)

- Source: `runners\vodka092-original`, detached at official/main 330ec304 (0.9.2), no change of ours; quick build EFEB3290 = `bin\larp-134-official-092.exe`. `runners\vodka092` is OUR stack with 0.9.2 being merged in, unfinished, not the original.
- Run by `victory-cache\scripts\look_original.ps1`: staged as `bin\larp-134-v6.exe`, cache `PrivateBuildV6\cache`, `-CleanEnv` (none of our switches), 720p inside, `fast-drive-slow-day` like G.
- The translator is the same in 0.9.1 and 0.9.2 (signature d2162ef5, 0 shaders without a stored translation). **Yet the driver had to make its part of the pipelines again**: its cache holds those of our patched shaders. Same name and folder do not avoid that when the shaders differ. Warn before running an original build.
- The original starts 8 compile workers on this PC; `LARP_PIPELINE_WORKERS=32` uses 30 threads and does not change the identity.
- The driver's cache files of V7 (3b779ae5.f28135fa.*) are saved in `@WORK@/old\amd-shader-cache-v7-20261225`.
- V7: `LARP_JOB_ORDER=<percent>` written (apps/larp title_opt/job_order.rs), 4 tests pass, not built into an exe, not driven, not committed.

## 2026-12-26 00:08 - Far trees: the original Vodka 0.9.2 looks the same (user's eyes, drive J, 720p). Not a fault of ours; closed.

- The vanishing near trees were ours (the draw skip, off since 980aa173).

## 2026-12-26 00:15 - The wait chain: jobs in line while a worker sleeps (jon, larp-134-v7me.exe 12CDC256, fast-drive-short)

- `LARP_JOB_ORDER=2` (jobs of kinds the main thread was found waiting for go one priority up, learned live), one drive each: 35.7 -> 35.6 fps, 571 -> 562 ms, 106 / 104 W, 116 / 116 W GPU, load 64 / 62%, busiest 77 / 76%, 1% low 16.9 -> 19.9, 0.1% low 10.7 -> 13.8 (one drive: within the spread). Moved 1,219 jobs a turn.
- Recorder: chain's time in line 4.73 -> 4.33 ms a turn. Jobs moved: median 7.8 us in line, 2% of their time over 500 us. So the order works for them, but it is not what holds the chain.
- **What does: of 3.3 ms a turn in line in the main queue, 2.2 with a worker free that takes from it** (`job_free.py`). 13 workers serve the two main queues (8 + 5). The title wakes one for each 16 of outstanding weight.
- Earlier blunt trial (jws, `LARP_JOB_SHARE=4`): 1% low 26.9 / 24.5 / 22.7 against 18.6 - 19.8 of the look setting in the same sweep, but 1 fps less.
- New: `LARP_JOB_ORDER_WAKE=1` wakes one sleeping worker for a job of a kind waited for. Being driven (tag jw).
- Tools: `chain_total.py`, `job_prio.py`, `job_moved.py`, `job_free.py`, `under.py`, `lows_all.py`.
- From 00:06 all drives show the performance counters (user's wish): not to be compared with older numbers unless run with `-NoOverlay`.

## 2026-12-26 01:25 - The title's job workers: from its wake rule to our own loop (quick builds of v7/stack, fast-drive-short, 2.30 GHz, counters shown, LARP_HEAP_PULL=1, job recorder on)

- **Correction:** `idle_workers.py` / `line_what.py` first paired jobs handed straight on with older puts; "28 ms of the second group's time unused" was partly that. With each put used once: the first group is full, queue 0 has a line and nobody of the second runs for 3.3-4.0 ms a turn. `stretch.py`: all five of the second group out for 0.5 ms and more, 4.2 times and 10.9 ms a turn; meanwhile the first group takes ~2,400 jobs.
- Not the cause: Windows (all 13 workers on all cores, priority 2, 98% of the wakes land under 20 us); wrong "idle" flags (21 a second).
- `LARP_JOB_SPREAD` (wake one while a line lasts, title's loop kept), jsn, two drives each: off 35.1 / 34.6 fps, 579 / 590 ms; 5 us 36.3 / 35.5, 561 / 574; 30 us 36.1 / 36.1, 561 / 567. CPU 105-107 W, GPU 116-121 W. Better numbers, but the second group's gaps in the trace were unchanged.
- **`LARP_JOBS_OWN=1` (commit e628383a): the worker's whole loop is ours.** Both groups take from both queues, whoever puts a job sees to it that somebody comes. First start crashed (the second queue does not exist yet when the first workers start), fixed, tested.

| one drive each | fps | under 30 | 1% / 0.1% low | CPU ms | CPU W / load / busiest | GPU W | main waits | in line | jobs on the chain |
|---|---|---|---|---|---|---|---|---|---|
| jo0 (title's loop), jxn-2 | 35.8 | 8.5% | 18.8 / 7.9 | 558 | 104 / 62 / 75 | 120 | 17.51 | 4.39 | 13.07 |
| own, jyn-1 (D21E62E6) | 35.9 | 5.9% | 25.2 / 20.7 | 609 | 107 / 67 / 74 | 116 | 17.82 | 3.79 | 14.03 |

- Job time a turn 194.9 -> 210.0 ms for 13 workers: at least 15 ms if shared perfectly, and the main thread waits 17.5. So a better hand-out alone has 1 to 2 ms to give; the rest needs shorter jobs or more workers.
- Of what is left in line, half are batches (visibility culling `23e00f0`, 129 at once) behind their own siblings.
- Running (jz): 12 + 5 workers; three looking out for 100 us; one woken at a time without looking out.

### 01:35 - jz, one traced drive each (e628383a, counters shown)

| | fps | under 30 | 1% / 0.1% low | CPU ms | CPU W / load / busiest | GPU W | main waits | in line | jobs on the chain | job time a turn |
|---|---|---|---|---|---|---|---|---|---|---|
| title's loop (jo0) | 35.8 | 8.5% | 18.8 / 7.9 | 558 | 104 / 62 / 75 | 120 | 17.51 | 4.39 | 13.07 | 194.9 |
| own, one woken at a time (owlean) | 36.0 | 4.8% | 24.6 / 20.7 | 571 | 105 / 63 / 75 | 120 | 17.57 | 4.87 | 12.65 | 192.2 |
| own, two, 20 us (own) | 35.9 | 5.9% | 25.2 / 20.7 | 609 | 107 / 67 / 74 | 116 | 17.82 | 3.79 | 14.03 | 210.0 |
| own, three, 100 us (owspin) | 36.3 | 5.0% | 23.0 / 16.7 | 630 | 108 / 70 / 75 | 118 | 17.46 | 3.44 | 14.02 | 210.0 |

- **The main thread waits 17.5 ms whatever the hand-out does.** Workers kept busy at once make each job slower by what the line gets shorter. Likely two busy threads sharing a core (23 busy threads on 18 cores) or memory; which of the two is not measured yet.
- So the hand-out is not what holds the frame. Less CPU work, anywhere in the process, is.
- 12 + 5 workers (ow12): crashed in the title's own code at image+0x15dbf6a before the drive. Not usable as it is.
- `LARP_JOBS_OWN` now wakes one at a time and does not look out, by default. Off unless asked for; candidate for the next sweep because of the lows (one drive: not proven).

## 2026-12-26 01:46 draw work by part, SSD reads that do not overlap

- Turn waits by tail (wait_tail.py, 300 turns each, one drive each): p99 jo0 33.6, owlean 33.9, own 35.9, owspin 35.4, js7 30.7 ms; longest single wait 32.5 / 23.3 / 25.7 / 21.7 / 21.1 ms. The better 1% / 0.1% lows of the own loop are not proven.
- Trace ka-1-tw1 (exe B761CCDE, own loop + pulls, counters shown, profiler on, 566 ms CPU a frame): ours 230, title 220, Windows 53 (about 16 of it the profiler's own stack walks), AMD driver 29. State::bind 132 ms, 115 of it from about 4,800 indirect draws (24 us each).
- Title's own code is flat (kb-1-tw1): 208 ms in 12,199 functions, the first 20 hold 15%, 200 hold 45%. Hottest: 96f50 5.7 own / 11.2 with all below, 3261fd0 2.7 / 5.8.
- Reads off game (scratchpad ssd/r.c, ring.c; drive D, 64 KB, CPU at 2.3 GHz): through the file cache, new data 55 us CPU; again 16 us; past the cache, one at a time 34 us; past the cache in an I/O ring, 32 at once, 7-12 us.
- A file with data in the Windows file cache gets its uncached reads one after the other: 33 us each at 32 at once becomes 173 us after 200 cached reads of the same file; back to 33 us 20 s after the last cached use. Sparse flag: no effect (24 / 28 us). So the store must be read past the cache by everyone or not at all.

## 2026-12-26 02:15 frame memory from thread blocks (V7 source folder vodka077v5, quick builds, one traced drive each, counters shown)

- Hot single instructions (cold_loads.py, cold_title.py on kb-1-tw1): the title's frame memory (31e30) had one shared word for all workers, 3.99 ms a frame. LARP_FRAME_BLOCKS=16 (off unless set): each thread takes 16 KB at a heap's top. Off game, 12 threads: 1257-1529 -> 23-30 ns a piece.
- kc-1-fb1 (BA641E9D): device removed 35 s after the start. My fault: cc8170 makes the heaps once, it is not the frame's start; blocks were kept over frames. 26784b0 is the start of a frame.
- kd-1-fb1 (7E79933B): the hook on 26784b0 was refused (heap_events has it), so blocks were off; the title stopped itself at 31f50, heap 1 full (17.9 MB used from the bottom). NOT explained. Three older stops at 31f50 (12/22, 12/23, 12/24) had the word at 0: heaps not made yet, another cause.
- ke-1-fb1 (E91FC97D): ran to the end, blocks on. Least room left: heap 0 1977, 1 8543, 2 1322, 3 8962 KB.
- kb-1-tw1 -> ke-1-fb1, ms a frame: frame memory 3.99 -> 0.99, drawpacket_built with all below 8.29 -> 4.78, heapfeed::written 4.70 -> 3.47, table records read 3.60 -> 2.86 but set_table 1.76 -> 2.34 (LARP_TABLE_AHEAD now off by default).
- Whole: 33.8 -> 33.6 fps, 584 -> 600 ms CPU, 105 -> 106 W. No gain shown; one drive each, spread between equal drives is about 10 ms.
- Card-side copies (LARP_HEAP_PULL=1) are the default in the source from e69c8ced on; the play build is unchanged.
- Drives are waited for by scripts/watch_drive.sh (game process and failure lines); trace_at_flight.ps1 ends when the game has ended.

## 2026-12-26 02:18 why the CPU per frame looked as if it rose (user's question)

- Play build v7ur tonight, counters shown, no profiler (kfn-1-pwc): 36.3 fps, under 30 7.8%, 517 ms CPU a frame, 104 W, load 59%, busiest 75%.
- Quick builds, no profiler: 558-590 ms (jo0). The ~498-500 ms ones of 12/25 (tree1, jbn, jcn) had the draw skip that hid near trees: not valid. Same exe line with it off: 577 (tree2-1-me0).
- Profiled quick builds of tonight: 596 (ka), 584 (kb), both the same setting, 600 (ke). So equal drives differ by up to about 15 ms.
- Not yet known: what the current source needs in a full build. Quick against full is not measured on the same source.
- Next lever: the ~1,700 mesh draws a frame whose record the card fills (skipping them saved ~75 ms, but 42% of those empty in title memory do draw). They have to be made cheap, not left out.

## 2026-12-26 02:27 V7 fae0e177: what the translation of a draw costs; plain full build v7va started

- Of the correction to the entry before: the play build v7ur was built WITH the old profile (full_v7ur.ps1, -Cprofile-use). The quick builds have neither fat LTO nor profile. So 517 against 558-600 ms is not only source.
- ke-1-fb1 (tree.py): running the recorded lists 178 ms a frame, ExecuteIndirect 124, State::bind 141 in all (about 10,900 binds, 13 us each), all D3D12 calls and the AMD driver under them 23.
- larp-list: 0.91 instructions a cycle, 2.1 last-level misses per 1,000 (12/23, V7g): the translation executes much, it does not wait for memory. ~27,000 instructions a bind by estimate. Flat: no source line above 2.6 ms.
- Counters (20261226T023641Z-3ed66225): 12,739 transient tables, 101,686 entries a frame, 40,281 of them by place, 27,362 carried.
- All 18 cores evenly busy: no core parking (CPMINCORES 100). Workers share their core with another busy thread 48% of their time, our list threads 68% (twins.py).
- LARP_FRAME_BLOCKS=16 on by default. App tests 45 passed (title_opt).
- Next: v7va (plain: fat LTO, one unit, native, no PGO) against pwc: va0, va1 (LARP_JOBS_OWN=1), three drives each.

## 2026-12-26 02:57 sweep vas: plain full build v7va 45317E35 (fae0e177, fat LTO, native, no PGO, 13 min, 0 WHEA) against the play build v7ur 48390A7F (old profile)

Counters shown, 720p inside, 2.30 GHz, fast-drive-short, three counted drives each, first of the ten left out.

| label | fps (whole / lows_all avg) | under 30 | 1% low | 0.1% low | CPU ms | CPU W | load | busiest | GPU W | 3D |
|---|---|---|---|---|---|---|---|---|---|---|
| pwc | 36.1 36.8 36.2 / 36.6 | 7.8% | 23.4 | 18.3 | 522 | 104 | 60% | 76% | 118 | 86% |
| va0 (title's job loop) | 37.6 37.4 37.4 / 38.1 | 3.5% | 24.7 | 19.6 | 497 | 103 | 58% | 76% | 123 | 88% |
| va1 (LARP_JOBS_OWN=1) | 37.3 37.3 / 38.0 | 2.5% | 25.3 | 17.3 | 497 | 104 | 59% | 76% | 121 | 88% |

- **va1 stopped in 2 of 5 drives** (vas-6, vas-10; exit 13; int3 at title 31f50, heap 1 full from both ends at about 18 MB, 1-1.5 s after the world was there; 12-13 MB were free at frame 100). Same as kd-1-fb1. All three with LARP_JOBS_OWN=1; none without it. The own loop stays OFF, and brings nothing in the full build. Cause open: a frame's memory seems to go to more than one frame's jobs after the teleport.
- Correction: frame blocks are not at fault (off in kd, on in va0's three clean drives).
- watch_drive.sh now knows "first-chance exception 0x80000003/4"; improve_here.py leaves such drives out without a word: look at exit= in the batch output.
- Save unchanged after the sweep (compared with the copy taken before).

## 2026-12-26 03:05 play build is now v7va 45317E35 (V7 fae0e177, not pushed)

- vap1 (fast-drive, va0): 40.2 fps, 1.0% under 30, none over 50 ms, 1% low 28.3, 0.1% 22.9, 447 ms, 104 W, load 58%, busiest 72%, GPU 128 W, 3D 92%.
- vap2 (fast-drive-short-day, va0): 38.0 fps, 2.0% under 30, 1% low 26.2, 0.1% 20.4, 476 ms, 102 W, load 56%, busiest 76%, GPU 124 W. (One drive each, no play-build drive beside them tonight.)
- Pictures: victory-cache\shots-1226 (long-new-before.jpg, day-new.jpg, day-bursts.jpg): trees near and far, cars, signs, water, night lights there. In one burst a passing road sign smears and leaves a faint green trace in the next picture: looks like frame generation, not compared with v7ur.
- NOT checked: fog, overcast, coast, walking in the city, an hour of play.
- manual.ps1: -Exe v7va, LARP_HEAP_PASS_AHEAD=2, LARP_JOBS_OWN=0. Back: `manual.ps1 -Exe larp-134-v7ur.exe`, or @WORK@/old\manual-before-v7va-*.ps1. warm.ps1: compiled after 21 s, identity 98fd2ec9.
- Still open: the translation of draws (State::bind 141 ms profiled, quick build) is NOT reduced. Plan: a fixed list of steps made once a pipeline. LARP_INLINE_GRAPHICS_BIND read: leaves the table lists as they are, would need new shaders: not taken.

## 2026-12-26 03:30 V7: LARP_PLAN_AHEAD (on), and where the views of a draw come from

- vat-1-va0 (full build v7va, traced): State::bind 107 ms a frame, not 141 (quick build). Our whole exe 180 ms, title 233, kernel 54.
- In bind the hot instructions are first reads of the pipeline's plan (about 20 allocations a pipeline). LARP_PLAN_AHEAD: their lines noted at the making (at most 96), asked for where the title sets the pipeline.
- pa-2-pa0 -> pa-1-pa1 (same quick exe C69A87F3, one traced drive each): bind 144.6 -> 140.5, asking costs about 2, lists replayed 181.4 -> 179.2 ms a frame. Totals 597 -> 592 ms, 34.1 -> 34.6 fps, 107 W, load 65%, busiest 76%, GPU 112 -> 118 W: inside the spread. Kept on.
- The title fills all transient tables in two functions: 4d9efd0 (own 2.06 ms, with all below 3.46) and 4eec8e0 (none seen). 4d9efd0 copies the 32-byte record of each bound view object ([[view+18h]]) into the table. Records of plain buffers and constants carry our answer already (words 3-7 are ours).

## 2026-12-26 03:37 V7: no fetch ahead for records that carry their answer: no gain, taken out

- pb-1-pa1 (D8247890) against pa-1-pa1 (C69A87F3): State::stand 42.3 -> 43.3 ms, bind 140.5 -> 142.0, lists replayed 179.2 -> 180.6, 592 -> 587 ms CPU, 34.6 -> 34.4 fps, 107 W, load 65%, busiest 76%, GPU 118 -> 120 W. Nothing beyond the spread. Patch kept: @WORK@/old\v7-no-fetch-for-carried-records-20261226.patch.
- One traced drive does not resolve 1-2 ms of bind. Before more rewrites of bind/stand: a bench off the game, with tables and records taken from a drive (tablefill/replay.rs has the start of one, feature "replay"), ns a bind, results compared bit for bit.

## 2026-12-26 03:46 V7: bench of a table's list off the game, and why the dropped hints made it slower

- 951d7f25: `draw::tests::what_a_tables_list_costs`, `bindbench.sh`. As committed 888-901 ns a table (best of 40 rounds, 4 runs), skipping hints for entries with their answer 911-920 (4 runs), no hints at all 834-845 (3 runs). Same words in all: 543cba5b06a6e10d. All in this core's cache: "no hints" is not to be believed before the version with tables written by another core.
- So pb-1-pa1's +1 ms may be real, but one drive could not have shown it. Patch: @WORK@/old\v7-no-fetch-for-carried-records-20261226b.patch.
- RAM of the whole PC (`ram_drives.py`): vas 32.6-32.9 GB median, 33.2 most; tm1 of 12/24-25 33.6-34.5 / 38.2; tm1 with the 2 GB unzip cache 29.7 / 30.0.

### 03:47 the same bench with tables another core wrote (f3a78c47)

- ns a table, best of 40 rounds, 3 runs each, same words in all. Hints on: 886 / 898 / 888 in this core's cache, 1008 / 1021 / 1002 from another core. Hints off (`LARP_STAND_PREFETCH=0`): see the numbers in this core's cache 813 / 828, from another core 927 / 945 (third run: ).
- So the hints cost ~75 ns a table here, about 1 ms a frame at 12,739 tables if the game were like the bench. **It is not yet:** stand is 42 ms a frame in a quick build, ~3,300 ns a table built, three times the bench. Missing in the bench: real textures (residency, readiness, uploads), more different views, the other tables' state. Hints may pay there. Default left ON.
- Next for the bench: records and views from a drive, until its ns a table comes near the game's. Only then judge hints and the short path by it.

## 2026-12-26 04:11 V7: hints for staged views off (243c16ee), and the loop itself made faster

- Trace vat-1-va0: of stand's own 13.4 ms a frame, 2.6 are `StagedMemo::prefetch_ahead` (it reads entries that are in no cache), 2.2 the first read of the records another core wrote.
- Full build v7va 45317E35, 2.30 GHz, fast-drive-short, traced, counters on. `LARP_STAND_PREFETCH` 1 (vat-1-va0 / vq-1-va0) against 0 (vq-2-vp0): stand 31.40 / 31.95 -> 30.35 ms, bind 108.36 (vq-1) -> 106.76, list_entry_new 10.00 / 10.04 -> 10.77. Hints cost 2.8, 1.6 of waiting comes back. **Gain 1.1-1.6 ms a frame.** vq-1 / vq-2: 35.6 / 35.5 fps, 514 / 516 ms CPU, 104 / 105 W, load 60 / 61%, busiest 76 / 77%, GPU 119 / 117 W, under 30 fps 6.4 / 5.2%, over 50 ms 2 / 0. Totals do not show it.
- The bench had said ~75 ns a table, ~1 ms a frame: right in sign and size here.
- **Two traced drives of the same full build differ by 0.55 ms in stand** (quick builds: 1-2 ms). Judge small things in the full build.
- Correction to the 03:37 and 03:47 entries: hints are NOT nearly free; these read memory to find what to ask for.
- First version of the new default was wrong (unset still meant on); the bench showed it. 2,861 tests pass (run before that fix; after it the bench only).
- Play build not changed yet: its exe still has the hints on unless `LARP_STAND_PREFETCH=0` is set.
- Loop: `trace_pack_fast.py` (34 time slices, in memory) 36 s a trace, before 122 s and more one after the other; same result but for 25 of 1.28 million stacks cut at a slice's edge and 1 switch twice. `trace_drives.ps1` uses it (old: @WORK@/old\trace_drives-before-parallel-20261226.ps1).

## 2026-12-26 04:34 V7: constants by their place, LARP_AB (four switches in one drive), Tequila and Bogdy read

- Bench by kind of entry (ns a table of 9, written by another core): plain 600, constants 805, textures 1,160; a table costs ~390 before its first entry, then ~29 a plain buffer, ~50 a constant, 75-120 a texture.
- **`LARP_PLACE_CONSTANTS` (on, a74e7c3e):** constants in the fed heap named by their place, no lookup: 805 -> 576 ns a table of constants, 990 -> 945 of the usual mix, same words.
- Not comparing with the table before: 990 -> 978 of the mix. Dropped.
- **`LARP_AB=<switch>+<switch>,<seconds>`** from Tequila 8c104a81 (recompdev, GPL-3.0-or-later): switches turned while the game runs; read with `scripts\ab.py <pack> <victory.log>`. Plain on/off means mislead in a fast scene (user): ab.py fits draws, the drift of the scene and all switches together.
- Drive qb-1-qb (quick exe, 720p, 2.30 GHz, 32 stretches of 0.5 s, 433 frames), ms a frame with the switch ON:
  - PLACE_CONSTANTS: stand -1.96 +-0.73, stage_lists -2.34 +-0.96, table_constants -0.87 +-0.12. Kept.
  - STAND_PREFETCH: stand -0.01 +-0.74 (list_entry_new -2.35, paid again by the asking). Stays off; the full build's traces said off is 1.1-1.6 better.
  - PLAN_AHEAD: bind -1.09 +-2.18: nothing shown. Stays on.
  - TABLE_AHEAD: stand -2.38 +-0.77, bind -6.36 +-2.26: more than the reads it can save (2.2). It has the slowest pattern of the four, so the scene is mixed in. NOT believed; once more as the first switch.
  - Totals: +-9 ms, no use for changes of this size.
- Asking the switches once a list and not at each table (user): 17 ns a table slower, side by side. Dropped; two plain reads cost nothing measurable.
- **The bench drifts ~3% between runs minutes apart: compare builds turn by turn (`scripts\bindpair.sh`).**
- **Read, to bring in** (tequila-live.git, bogdy-live.git, tequila-neon-live.git here; mirrors on git.gtahub.st; none of these switches is in ours or in 0.9.2):
  - 86a13dac heap pass on three threads, waiters help: 22.2 -> 1.6 ms for a mix of changes to 58,000 views (their test program). For the worst frames.
  - 35d066e2 what a list held freed on the reaper thread: they saw resets of up to 46 ms.
  - 5118fb65 / 61e6e3bf card heaps and slab blocks made ahead: their single calls 26-47 ms. (Ours has LARP_CARD_HEAPS_AHEAD: compare.)
  - 2dadb251 constants of a list copied under one hold: 144 -> 36 ns a fill, expected 0.1-0.3 ms a frame.
  - 31b67df2 locked buffer objects read by the write watch: expected 0.7-0.9 ms a frame of the submitting thread. (We have LARP_OBJECT_CHANGED: compare.)
- Bogdy: AMD engine still 3.1.1 (read before); new are the launcher and an NVIDIA edition. Nothing for us.

### 12/26 05:20: what our own worst frames are made of, and texture uploads off the submitting thread

Long drive (`fast-drive`), 720p, 2.3 GHz, `LARP_PREP_PROF=1;LARP_LOG_HITCH_DETAIL=1` (settings `va0d` play build, `mpd` quick build). Reports: `slow_frames.py`, `mip_frames.py <run>`, `slow_in_trace.py`.
- Play build 45317E35, `20261226T073737Z-1428d1ef`: 20 frames over 40 ms. In them the preparing of the submission takes 15.9 ms at the median against 7.5 in ordinary frames; most of the 90th percentile is texture uploads (19.0 ms) and, in 4 frames in the first seconds of the world, tile mappings (12-24 ms).
- The two Tequila stall fixes (heap pass on three threads, list freeing) do not match our slow frames: at most 7 and 8 ms at once in our traces. Not ported.
- Texture uploads cost 2.7 us a copy and 0.05-0.07 ms a MB on the submitting thread: the count matters, not the bytes. Up to 6,543 copies in one frame (25 ms). About 95% of the copies are uploads from RAM, nearly all for textures seen for the first time; 5% are copies on the card.
- Tequila's pacing (48 MB a frame) alone changes little: first textures cannot wait. Ported with a cost per copy, and for coarser levels too.
- `LARP_EARLY_COPIES` (new, on): the loading thread records the copies as they land. Quick builds, long drive: before `20261226T075258Z-9f165475` and `20261226T080712Z-f36fbb3b`, after `20261226T081319Z-089dff74`: copies left on the submitting thread in long frames 359,817 / 337,480 -> 22,955; frames with over 5 ms of texture uploads 37 / 41 -> 6; uploads in frames over 40 ms, 90th percentile 10.0 / 13.9 -> 3.2 ms; preparing 24.0 / 25.3 -> 18.5 ms.
- **Frames over 40 ms did not get fewer: 43 / 40 -> 48.** One drive after, quick builds: no claim either way. The full sweep decides. Pictures not looked at yet.
- Open: one frame of 152.8 ms in `20261226T075258Z-9f165475`, 151.8 of it inside present.
- Two mistakes in the loop, closed: a hand-written wait sat 10 minutes on a finished drive (now `guard.py`: stops within seconds with a reason); `dev.sh` returned success for a failed build, so the drive `080712Z` ran the exe before (now it returns the failure and `try.sh` refuses an unchanged exe).
- One idea from start to finish: `try.sh <setting> <tag> [track]` (build and tests together 84 s, drive, reports).
- Frames over 90 ms after the load, last 40 drives (`find_stalls.py`): (a) 2 frames blocked in the swap chain's own Present, 152.8 ms (`20261226T075258Z`) and 178.7 ms (`20261226T040905Z`), nothing in our log or in Windows' events explains them, no trace has one: open, look again when a trace catches one; (b) 136-165 ms at the same place a second after the world appears (3,740 draws twice): start of the world only.
- `LARP_TABLE_AHEAD` retested as the fastest-flipping switch (`qt-1-qt`, run `20261226T082109Z-cf30116b`, quick build F24AA238, 31 stretches): stand -0.60 +-3.65, setting the tables +0.46 +-0.25, bind +2.00 +-11.91, everything -0.53 +-8.20 ms a frame. The -6.36 of qb-1 was noise. Stays off, closed.
- `stand`'s own 11 ms by source line (vq-2, full build): 2.1 reading the title's records, the rest pieces under 1 ms.

## 2026-12-26 05:50 sweep eas: plain full build v7ea 8D0A77FB (80a71a6c, fat LTO, native, no PGO, 12 min, 0 WHEA) against the play build v7va 45317E35

Counters shown, 720p inside, 2.30 GHz, fast-drive-short, three counted drives each, the first of seven (rl0, reads logged) left out. All exit 0. Save unchanged.

| label | fps (whole / lows_all avg) | under 30 | over 50 ms | 1% low | 0.1% low | CPU ms | CPU W | load | busiest |
|---|---|---|---|---|---|---|---|---|---|
| va0 (play build) | 36.9 37.7 37.5 / 37.9 | 4.4% | 0 1 1 | 23.5 24.8 23.6 | 19.5 17.6 17.9 | 486 | 102 | 56% | 76% |
| ea0 (early texture copies, pacing, constants by place, no hints) | 37.5 37.7 37.7 / 38.1 | 3.3% | 3 0 1 | 24.6 25.3 24.2 | 17.1 22.9 16.9 | 488 | 102 | 56% | 77% |

- Level within the noise on fps and CPU; 1% low 24.0 -> 24.7. Frames over 40 ms 82 -> 65 in three drives; the preparing in them 18.4 -> 11.7 ms (90th percentile 28.1 -> 17.5). GPU watts not read in this sweep. Pictures not looked at: play build not switched yet.
- **What the title reads** (`LARP_READ_LOG`, `reads.py`, short drive): 452 MB a second to memory, **55% of it read before in the same drive**, half of that under 1 s before. About ten blocks of 4-8 MB of levels.rpf come back every 0.41 s in lockstep for the whole drive (one 134 times in 90 s): 30% of everything read again; the first 100 blocks (548 MB) are 54%. A load / throw out / load loop. Cause open.
- Storage in the trace vq-2: 16 of 527 ms a frame on the workers, NtReadFile 9.3 ms of it all told. Reading around Windows' file cache costs the same CPU as a cached read (620,000 cycles a MB) and under half of a first read (1,430,000): only of use in new places (`readbench.py`).
- `LARP_STORE_CHECK_ONCE` (new, on, commit 1eaa257d, NOT in v7ea): a stored block's checksum is checked once ever, not at each read (1.5 ms a frame).
- `title_top.py`, `under.py`, `cold_title.py` had the title's address of an older start of Windows fixed in them: now read from the log (`titlebase.py`).

## 2026-12-26 06:05 streamed memory: why levels.rpf blocks come back every 0.41 s (open)

- New: `LARP_READ_LOG` also writes `<file>.lives` (every hand-out and release of 64 KiB or more with the title's call chain, pool and texture category use ten times a second), report `lives.py`; `LARP_STREAM_CATEGORIES=<percent>` raises the texture categories' budgets. Tools: `tdis.py` (disassemble), `title_refs.py` (who touches an address), `title_calls.py` (who calls a function).
- **NOT memory pressure:** pool 3.2 of 6.2 GB, no refusals, categories far under their budgets (textures 0.75 of 1.86 GB). `LARP_STREAM_CATEGORIES=200` changes nothing (300 against 296 MB/s handed out). Do not repeat.
- 160 of 296 MB/s handed out is given back within 1.5 s, all through one chain: 2215eca > 2592d0f > 2591226 > 4f8eb2d (the pager's release).
- The blocks are whole vehicles with their parts (chino, schafters, ...) and small props: `loop_blocks.py` unpacks and names them. Loaded, given back about 0.25 s later, asked for again 0.41 s after the last time, the same models along 2 km of road and also while standing still.
- **Not the test tool's doing:** the same route with the player moved along (`fast-drive-short-actor`, new track) loops the same (about 500 MB/s, 71-75% of it again in the standing part). The walk downtown at noon (`vice-city-downtown-1`) does not (about 60 MB/s). So it goes by place or hour.
- **Not the traffic's memory budget either:** its settings (title+6C04F58, 450 MB, share 0.55, 50 MB kept) and counters are now in the log (`v` lines): vehicles use about 80 MB and always fit; people do not fit 40% of the time. `LARP_TRAFFIC_MB=1500` makes all fit and changes nothing (302 against 318 MB/s). Do not repeat. Remaining: the title gives a map back as soon as nothing holds it, with 3 GB of its pool free.
- **Why it is reloaded, found (title functions):** 9d9030 = the streaming's step, once a frame. It goes through all loaded objects in 503 buckets (258b150) and asks `258be00(manager, object, work) -> keep?` for each. Object: +0 id, +0x1A state in bits 5-8 (5 = loaded), +0x18 bit 0x20 removal pending. State 5 with no users (4db64d0), no references (its module's +0x98) and the resident bit set returns 0 and the object is unloaded in the SAME frame. No grace period, whatever is free. 25768c0 cancels a waiting removal when it is wanted again. 9d9750 carries removals out, 2592c50 is the thread that gives the memory back, 32ac130 is unrelated (lights). The pools' limits: 2479690.
- Plan: `LARP_LINGER_S` = answer "keep" for a few seconds while the pool has room (asked again every frame, so nothing to remember for the title).
- All the title streams costs about 40 of 527 ms a frame in vq-2 (manager thread 11.7, storage 15.8, our mip and texture work 12, pieces 3, ray tracing 2.4); about half of the bytes are reloads within 1.3 s (`incl.py`).

## 2026-12-26 06:20 to 07:00 `LARP_LINGER_S`: what the title stops using stays loaded for 8 s (commit 193d332f, quick exe v7me)

- Correction: 25768c0 is the step for something wanted AGAIN (it cancels a waiting removal), not the one that queues the removal.
- `apps/larp/src/title_opt/linger.rs`: 258be00 answered with "keep" for objects unused for less than 8 s; the time shrinks to 0 as the pool goes from 60 to 85% of its budget or the card from 80 to 92%.
- **Not for every kind of object:** with all kinds kept, the title stopped while loading the world (int3 at 5248f91: a list of its own of fixed length ran out, run `20261226T092408Z-0c442de9`). Kinds let go and back within 20 s: 29 64%, 5 54% (15,199 let go in one drive), 2 37%, 3 35%, 40 35%, 44 31%, 7 30%. Default 5 and 29; `LARP_LINGER_KINDS=5,29,3,44,7,2,40` ran one drive cleanly and saved little more (reads again 27 -> 23%).
- Bytes, logged drives, to memory / read from disk or Windows' cache, MB a second: `fast-drive-short-actor` 429 / 183 -> 274 / 111 (again in the same drive 54 -> 27%); `fast-drive-short` 430 / 183 -> 260 / 105 (53 -> 26%). Handed out by the pager 296 -> 148.
- Traced, same exe (lt2-1-lo0 off, lt2-2-ln0 on, lt3-1-ln0 on with the title's question asked 4 times a second only; the trace is second 60 to 76 of the run). ms a frame off / on / on, asked less: the title's loading thread 14.0 / 10.1 / 9.7; the storage threads 15.4 / 15.2 / 14.3; file reads in Windows 8.8 / 6.9 / 6.8; pieces 4.3 / 3.2 / 2.7; the walk with our check 4.3 / 6.6 / 5.8. **Sum about 6 ms a frame (1%).**
- Whole drives, one each: fps 35.1 / 35.4 / 35.0, CPU 563 / 550 / 572 ms, over 50 ms 1 / 0 / 3. **Single drives scatter by +-10 ms: no claim on fps, CPU or lows from these.** The sweep decides.
- No fault in the long drive (`20261226T093446Z-4c0f0891`) and the walk downtown (`20261226T093844Z-626900c4`), 104-105 W. Pictures not looked at.
- Halving the bytes saves far less than half of the cost: the repeated blocks were the cheap ones (still in Windows' file cache or our unzip cache).
- Tests: larp-gpu 2,882, larp-hle 773, app 337 passed. Full build v7li (193d332f) started 07:00.
- `list_entry_new` in the full build (vq-1-va0): 2.7 ms a frame of its own, spread thin; 0.36 of it one atomic stamp. No single line worth a rewrite: any gain is in what it calls.

## 2026-12-26 07:30 sweep lis: v7li 8ABD032A (193d332f, plain fat LTO, native, no PGO, 12 min, 0 WHEA) against v7va 45317E35 and v7ea 8D0A77FB

Counters shown, 720p inside, 2.30 GHz, `fast-drive-short`, order va li va ea ea va li li ea va, first drive (va0) is the warm-up; the means below leave it out for fps, lows and CPU. All exit 0. Save unchanged, installed exe 121B4579.

| label | fps | under 30 | over 50 ms | 1% low | 0.1% low | CPU ms | CPU W | load | busiest | GPU W |
|---|---|---|---|---|---|---|---|---|---|---|
| va0 (play build before) | 37.8 37.9 37.6 | 1.5 3.3 2.3% | 0 0 1 | 24.9 24.1 26.2 | 18.8 18.9 21.1 | 487 485 490 | 102 | 56% | 77% | 122 124 122 |
| ea0 (early texture copies) | 38.2 38.0 38.0 | 1.9 2.0 2.8% | 0 0 0 | 26.5 25.8 25.8 | 20.1 18.7 21.2 | 473 477 485 | 102 | 55% | 76% | 125 123 123 |
| li0 (that + check-once store + 8 s of grace) | 37.7 37.8 38.3 | 3.3 3.2 2.2% | 0 0 1 | 23.1 25.6 24.4 | 16.4 21.4 18.4 | 468 467 455 | 101 | 54% | 76% | 126 127 123 |

- **CPU 487 -> 463 ms a frame (-5%), every li0 drive under every va0 drive.** The trace ties about 6 ms to the grace period and 1.5 to the store; the rest is not taken apart. fps level. **Lows not better: 1% low 24.4 against 25.1, 0.1% low 18.7 against 19.6, inside the scatter of single drives, but not a gain either.**
- Frames over 40 ms a drive: 18 / 16 / 17; preparing in them at the median 17.1 / 13.4 / 10.4 ms. What is left in them is mostly waiting in present.
- Pictures of li0 (`shots-1226\lip1`, `lip2`: long drive night and day, short drive by day, six in a row for motion): clean by eye, no matched reference.
- **Play build switched to v7li** (manual.ps1; before: `@WORK@/old\manual-before-v7li-20261226.ps1`), caches warmed (21 s).
- **The card is close to its limit even at 720p:** 80 sensor samples of these drives: 3D queue about 90% busy at 37.9 fps, 84% in the slowest third (35.2-35.4 fps), 2,160 MHz, 124 W. So less CPU alone can give at most about 10% more fps here (16% in the slow parts); after that the card's own work has to shrink. Busy is not the same as fully used: 124 W of 230 says it waits inside its work (barriers, memory). Not looked into yet with this build.

## 2026-12-26 08:00 where the card's time goes (v7li, 720p, 2.30 GHz, fast-drive-short)

- GPU queue trace lig-1-li0 (`gpu_drive.ps1`, `gpu_gaps.py`): main queue at work 24.2 of 26.9 ms a frame (90%); still 1.8 ms because the CPU had not handed in the next work, 0.8 ms waiting on the card's other queues. **The card is the limit here; the title stands about 10 ms a frame in its present, waiting for it.** So the busiest thread cannot rise much over 76% unless the card's work shrinks.
- Card times (setting `lic`): 23.2-23.4 ms; between lists 3.4-3.9, of it work handed in and not begun 2.2-2.4 (about 12 hand-overs of 0.16 ms, the same with and without a wait for the copy queue: it is the hand-over that costs; the title submits 9-10 times a frame, a fence signal behind each); ray-tracing structure builds 2.1-2.6; upscaler 0.8; depth twins 0.6.
- `LARP_RT_FAST_TRACE=0` (lfa, on / off / on): builds 2.14 against 2.12 ms, fps 36.9 against 36.9 / 37.3. No effect: closed.

## 2026-12-26 08:45: ray-tracing meshes built twice, and what the card really waits for

- **Why twice:** the title builds a mesh as soon as it is loaded (`291a00` makes the record, `4ee12f0` queues it, the frame function `3260db0` records all of them) because its finished structure is not attached yet (`object+0x110` empty). 83% get it within 0.3 s, half after 0.10 s, and the mesh is then "unpacked", which on PC is a second full build after decoding points and indices again.
- **`LARP_RT_ONE_BUILD=1` (new, off by default):** the unpack is a copy of the first build if built from the same title memory, untransformed, still standing. About 45% of unpacks; 47% are turned by a transform (real rotations, cannot be copied); the rest had no first build or it was gone. None refused.
- Card, same exe 7A1F9109, runs `20261226T112114Z-42c8ed00` (on) and `20261226T112305Z-bf6a002e` (off): unpacks 0.56 -> 0.39 ms, built and updated 0.73 -> 0.70, top levels 0.76 -> 0.75; whole card 23.22 -> 23.17. fps 36.0 -> 35.6, CPU 567 -> 585 ms, CPU 105 -> 104 W, GPU 119 -> 117 W (one drive each: scatter). **My estimate of up to 40% of the 2.1 ms was wrong.** To be judged in the next sweep.
- Pictures night and motion (`shots-1226\one-build-night.jpg`, `one-build-motion.jpg`): nothing wrong by eye; the camera is not at the same place in each pair. Day track pictures NOT taken (run cut off).
- **`LARP_QUEUE_COALESCE=1` again** (`20261226T113330Z-ef77efa3`): waits a frame 10.0 -> 9.2, gaps 4.91 -> 5.06 ms, card 23.04: nothing. It stops at every fence signal and the title puts one behind each submission.
- **Biggest single item of the card's frame: 4.9 of 23.2 ms between lists.** Submissions already handed in and not begun: 12.6 a frame, 2.35 ms (0.19 ms each); lists inside one submission: 122 a frame, 0.61 ms (0.005 ms each). A submission not yet sent by the CPU: 1.95 ms. Next: join submissions across the signals.
- `script_camera_not_created` (drive ends 3 s into the world, exit 10): the bench's camera script, not a crash; 7 of 1,370 runs.
- **My mistake:** a picture run stopped by `guard.py` (limit too short: two tracks need ~330 s) left the test build 7A1F9109 installed as `larp-134-v6.exe` from about 08:34 to 08:40. Put back from `larp-134-pgo.exe`, 121B4579 verified; turbo on. `guard.py` now puts exe and turbo back itself when it stops a drive. Save: 265 files, all identical to the 02:39 backup.

### Joining submissions: what it can really save (`gpu_join.py`, trace lig-1-li0, no new drive)
- 13.1 pieces of work a frame on the main queue. If each were held at most 1 ms on the CPU, and never while the card would run dry, 7.6 a frame could be joined to the next. **The card's idle time between exactly those is 0.02 ms.** It stands still (0.83 ms a frame, both pieces handed in) where the next came too late to be joined.
- So the 2.35 ms "sent and not begun" is mostly start and stop inside the pieces, not waiting. `qm1` joined 0.8 a frame for 0.06 ms: ~0.07 ms each, about 0.5 ms a frame at best (2%) for all 7.6 (estimate, one drive), at the price of fence signals up to 1 ms later. Worth doing, but not first.
- Larger and still open: 1.95 ms a frame where the card has nothing because the CPU has not sent the next piece (0.8 times a frame, up to 8 ms at once). That is the CPU's wait chain itself.

## 2026-12-26 10:05: memory remaps moved off the drawing queue (01433074, full build v7tq 431A8C51), now the play build

- **Found** (lat-1-li0, card queue and CPU threads in one recording, v7li): the longest gaps of the card's main queue hold rows of `UpdateTileMappings`, one per (buffer, heap), about 0.63 ms each. 15 gaps with 10 or more waits, mean 8.8 ms; 21 with 4-9, mean 3.4 ms.
- **`LARP_TILE_QUEUE=1`** (off in the exe, on in manual.ps1): all mappings go to a compute queue of their own, behind the copies sent before; both host queues and later copies wait for them; what an ended buffer mapped goes out once the submissions of its time are done. `LARP_TILE_LOG=1` says what is mapped (one drive: 3,337 calls, median 1 a send, most 25). Tests: larp-gpu 2,882 passed, 0 failed.
- **Gaps, one recording each:** rows of 4 and more waits 36 -> 0 (full build, tat-1-ta1) and 35 -> 0 (quick build, ltr). **But the main queue's gaps in all did not shrink: 1.27 -> 1.69 ms a frame (full), 2.11 -> 2.77 (quick).** Work handed in too late by the CPU rose 0.42 -> 1.29 and 1.26 -> 2.48 ms; work handed in and waiting fell 0.87 -> 0.43 and 0.92 -> 0.39. Not explained: either the CPU's lateness was hidden behind the remaps, or it is scatter between drives. The remap calls themselves are not it (0.15-0.19 ms a frame on the sending thread).
- **Sweep tas** (night, fast-drive-short, 720p, 2.30 GHz; 4 drives v7tq, 3 v7li, 3 v7tq + `LARP_RT_ONE_BUILD=1`): fps 37.7 / 37.6 / 37.7, CPU 473 / 470 / 473 ms a frame, 101-102 W, load 54-56%, busiest 76%, GPU 120-126 W; mean 1% low 26.2 / 25.9 / 25.1, mean 0.1% low 20.0 / 18.5 / 19.5.
- **Sweep tad** (day, 3 and 3): fps 38.3 / 38.1, CPU 458 / 456 ms, 100-101 W, load 53-55%, busiest 76%, GPU 122-126 W; mean 1% low 27.0 / 25.8, mean 0.1% low 20.2 / 19.7.
- **So: no change in fps or CPU; lows a little higher on both routes, inside the scatter of single drives (0.1% low 16.3-22.8).** `LARP_RT_ONE_BUILD` shows nothing either: stays off.
- Pictures night and day, six in a row for motion (`shots-1226\tq-night.jpg`, `tq-day.jpg`, and `-motion`): clean by eye, no matched reference.
- Play build switched (before: `@WORK@/old\manual-before-v7tq-20261226.ps1`), warmed (21 s compile). Save: 265 files identical to the 02:39 backup, compared before the switch.
- **Next:** the sending thread sleeps 9.6 (li0) / 7.6 (ta1) ms a frame in `list::thin::Recording::wait_for_change < Batch::finish`, waiting for lists to be translated, and runs 9.3-9.5 ms itself, 7.8-8.0 of it in `Host::submit`.

### 10:30: who the sending thread waits for (`list_late.py`, `list_cost.py`; tat-1-ta1 and lat-1-li0, no new drive)

- tat-1-ta1 is one recorded drive of v7tq: 36.1 fps, 484 ms CPU, 101 W, load 55%, busiest 76%, GPU 120 W, 1% low 24.1, 0.1% low 16.9.
- 7.6 (ta1) / 9.6 (li0) ms a frame asleep; 98% of it is ended by a list worker finishing. That worker RUNS 94% of the time, is asleep 6% (mostly `HeapPassGate::turn`), never lacks a processor. On average 9.2-9.3 of the 12 workers run meanwhile. So it is work, not a wait for something idle.
- 73-75% of that worker's time is under `execute_indirect_back` (indirect draws of one list). Lists over 40 chunks are cut already (`LARP_LIST_SPLIT`); 24 was tried and brought nothing.
- The card stands still in only 0.41 / 0.27 ms a frame of these waits: the rest is covered by work it still has.
- The 12 list workers run 172 ms a frame (recorded, full build): `bind` 121 with all below; of it `prepare_with` 81, `stage_lists` 45, `stand` 34. AMD's driver: 8.7 under ExecuteIndirect, 7.0 under bind's own calls.
- Not started: the fixed list of steps made once a pipeline, in place of `bind`'s general path.

## 2026-12-26 10:30: new main line: Hustler (direct draws, no translation), built here from source

- **User's ruling (12/26 ~10:00):** V7's work on the translation was "local maximum"; Hustler is "a global maximum optimization, what we really need". V7 stays as it is (play build v7tq) and is the yardstick.
- **What it is:** the engine's own draw functions (48 replaced, 36 listened to) call D3D12 directly on the engine's threads. No console command lists are read, so V7's 12 list workers (172 ms of 484 ms CPU a frame) have no counterpart. Programs are made once, ahead, into a pack; ~101,000 pipelines are compiled before the first play.
- **Source:** Hustler AMD beta 7 (Macko/hustler-amd, 6c788106f; zip sha256 367017d6..., equal to the published list), and the original skodar/CoinTosser 9defafee4 for reference. Both from git.gtahub.st. **None of the ready-made exe files were run.** Read before building: no git dependencies, build scripts only compile C, the game gets no network, saves only under `LARP_DATA_DIR`.
- **Folders:** `runners\hustler\` (`amd-src` source with a local git, `target` build, `run` the game: `run\hustler.ps1`, `run\drive.ps1`, `run\own` data, cache, pack, logs, shots). Own copy of the save (265 files, equal at the time of copying).
- **Build:** `RUSTFLAGS="-C target-cpu=native"`, their release profile (fat LTO). `hustler.exe pc-program <game exe> <out> d137` then makes the program from the owner's own game file.
- **Pack made from V7's own cache** (`created-pipelines.bin`, `created-shaders.bin`), no 650 MB download: `make-pack --card rdna2` with `LARP_AMD_FAST_FP=1`, `LARP_KILLS_GO_ON=all` and their `amd-choice.txt`: 27,822 programs, 896 MB, 3 min 26 s. 12 compute programs were refused (12 of 15,033 sets).
- **Cause of the 12:** programs that look up the triangle a ray hits have an extra register; the AMD port's writer (`translated.rs`, `structures`) always says "does not look up". The original's `packmake.rs` sets it from the registers. Fixed the same way here.
- **First preparation:** 101,177 pipelines asked, about 10 min on 34 threads, 0 refused by the driver, 13 could not be made (the 12 above).
- **Added to its scene runner:** `fly NAME FILE`, a camera path measured frame by frame, so `fast-drive-short` runs there too (`run\own\scenes`). Read with `victory-cache\scripts\hustler_pace.py <name>`.
- NOT yet shown at this point: that it runs a whole drive here, its speed, its pictures.

### 10:40 correction: the product stays V7; Hustler is the reference

- **User's ruling (12/26 ~10:35):** "the idea was to improve V7 not fix hustler", and "we should compare the original version with our optimizations later, to get a real baseline". The 10:30 heading "new main line: Hustler" was my misreading. The goal is Hustler's technique (the engine draws straight through D3D12, nothing translated a frame) INSIDE V7.
- **Not assumed:** that V7's optimizations are better than theirs. None has been compared. Where both solve the same thing, a measurement decides.
- State reached: pack complete after the fix (15,033 of 15,033 sets), 101,189 of 101,190 pipelines ready; it starts here and draws the night street of `fast-drive-short` on the RX 6800. Stopped after 80 s. **No speed measured** (the pictures it dumped slowed it).
- For the later baseline: use the source as released (first commit of the local git in `amd-src\hustler-amd-beta7`, 42cd7f9), not the tree with my two changes (the 12 programs, `fly`), or name both.

### 11:00: the direct renderer compiles inside V7 (branch `v7/direct`, folder `runners\v7direct`, not pushed)

- **Way in:** Hustler's older versions ran this renderer inside a larp layer behind `LARP_PC_RENDER=1` (still in its source, `apps/larp/src/run.rs`, not compiled any more). Same plan for V7: switch `LARP_DIRECT=1`; without it V7 draws as before.
- **Taken:** renderer (about 40,000 lines with tests), its memory, files and window parts, and the engine fixes it rests on. **Left out, V7 has its own:** start, settings, menus, scenes, mods, input, saves, tasks, gameplay tweaks. One door: `crates/hustler-pc/src/direct.rs`.
- Against V7's crates only 28 places did not fit at first, 4 of them in the renderer.
- NOT done: wiring into V7's start, so nothing runs yet; no speed, no picture.
- **User (12/26 ~10:55):** the ideas that worked on the translation may help here later, keep them noted -> `V7-DIRECT-IDEAS.md`.

### 10:57 (clock): V7 now stands on Vodka 0.9.2 (user's wish), direct draws wired in on top

- **Base:** branch `v7/092` in `runners\vodka092` = Vodka 0.9.2 (330ec304) + all of V7 up to v7tq (01433074) + `v7/direct`. The merge begun on 12/25 was complete in the files but never compiled or committed; it compiled at once (7fe535c0), V7's later work came in with 6 small conflicts (94f637a8). New work goes here, not into `vodka077v5`. `dev.sh` builds from here now.
- Trap: two source folders of the same workspace must not share a cargo target folder without new file times (`touch`): cargo took the other folder's crates for current and reported errors that were not there.
- 0.9.2 says of itself: 0 shader rebuilds, 0 changes of the translation table; keep the cache.
- **Full build v792** (94f637a8, the same profile as v7tq: fat LTO, one unit, native, no PGO) running; drive setting `n92` = ta1's settings with it.
- **Direct draws** (c2ce08f8 and after): `LARP_DIRECT=1` + `LARP_PC_RENDER_PACK` + `LARP_DIRECT_CACHE`; V7's settings file, variables and F10 menu reach the renderer (`apps/larp/src/direct.rs`). Settings `dd0` (quick build, only whether it runs) and `dd1` (full build, for numbers). NOT started yet at this time.

### 11:01: first start of V7 with direct draws (quick build C8A5435C, isolated test data)

- **It runs:** card, 84 engine functions replaced, window at 2560x1440, XeSS frame generation and FSR loaded, V7's settings file taken (720p drawn, 2x, cap 60). 8 recording threads (V7's own), V7's sound, input, mods and title cuts in the same process.
- **Stopped 25 s in, division by zero at title +0x28f03e8:** the game called the console's own upscaler library (knows 1920x1080 only). The direct renderer's answers were not in the import slots of `amd_fidelityfx_loader_xbox.dll`; now they are.
- V7 patches that found the code taken by the renderer and stayed out by themselves: extended heap allocation, two heap sizes, alias pool, record pool, "meshes of no groups".
- Pipelines are prepared per exe path (AMD's driver keeps its half there): `bin\direct_prepare.ps1` (no game, ~10 min, once per driver and pack). The driver's shader store of `larp-134-v6.exe` copied first to `@WORK@/old\driver-shaders-larp-134-v6-20261226-before-direct` (3.6 GB, current driver only).

### 12:50: catching up on 11:01 to 12:50 (V7 on Vodka 0.9.2; branch `v7/092`, not pushed)

**V7 on 0.9.2 through the translator (`larp-134-v792.exe` 2201170E, setting `n92`) against the play build v7tq (`ta1`), 720p, 2.30 GHz:** ta1 38.1 / 38.5 / 38.8 fps, 1% low 22.0 / 25.4 / 26.2, 0.1% low 14.6 / 17.9 / 20.1, 454-467 ms of CPU a real frame, CPU 102-103 W, GPU 119-125 W. n92, ONE valid drive: 38.8 fps, 28.1, 23.6, 460 ms, 103 W, GPU 122 W. Level or better; pictures and the day drive not looked at yet, so not the play build.

**Direct drawing, laps ddB to ddE (quick builds):** ddD 24-31 fps, 418 ms a frame, GPU 109 W 91%, CPU 93 W; ddE 27.8 fps, 1% 8.2, 0.1% 4.1, GPU 100 W 89%, CPU 92 W, 419 ms. **NOT valid for speed:** our drive settings have `LARP_D3D12_DRED=0`, and the renderer took the variable's presence for "on": full crash recording, about 16 ms of CPU a frame. Fixed in 569ca730.

**User (12/26 ~11:50):** all of V7's improvements into the direct draws BEFORE the next drive. Done by code and tests, list in `V7-PORT-LEDGER.md` (e9b777be). Commits: 2ef3293c, cca20fa6, 569ca730, c2a0b2f3, e9b777be.

**Traces read again without a drive (`xperf\ddE-1-dd0.pkl`):**
- Processor time, 10,487 ms a second: the game's own code 47%, ours 22% + copies 5%, Windows 13.5%, AMD's driver 5%.
- World's first frame, 841 ms: 340 of it Intel's frame generation starting up; now it does with the menu.
- Memory made on drawing threads: up to 90 ms for one piece of the shared heap, 570 ms in 20 s for ray-tracing memory (up to 9 ms each); now threads make both ahead.
- `Recorder::arguments` (240 ms a second) is flat, no line over 14: not worth tuning alone.
- Reading files: 290 ms a second in Windows, only 64 of it copying. Three other ways measured off-game, none better (V7-DIRECT-IDEAS.md). Do not repeat.
- Card: 26 textures a frame (8 MB, 1.1 ms) were copied to the processor by a guess; now those it asks for (two doors: opening the texture, the game's function 4FD2940), as V7 knows them.

**Tests of the renderer, one after the other:** 375 pass, 4 fail; the same 4 fail in Hustler's untouched source (42cd7f9).
New tools: `scripts\card_waits.py` (threads asleep in the driver's memory calls), `scripts\pack_lines.py` (hottest source lines from a pack), `scripts\hang_chain.py`, `own_callers.py`, `windows_by.py`.
Running: full build v7df (e9b777be) and the preparation of the pipelines for `v7e.pack`. Next: one traced drive `dd1` against ta1.

### 12:59: two faults of the direct renderer on Radeon found by its own tests, fixed (4fc86083)

- **Occlusion answers never reached the game:** the card counted right (24, 0, 64 in the test), but `ResolveQueryData` straight into the title's memory (a buffer mapped piece by piece) leaves nothing there with AMD's driver 32.0.21045 and reports nothing. Same path for the game's own card clocks. Now through a plain buffer and a copy. In Hustler's untouched source too.
- **"No constants" read as 1:** the console's own empty record got the empty view of a texture; read as constants a Radeon card gives 1. Now a view of noughts.
- Third test: a race of the test itself (four dispatches writing one place), fixed in the test. Suite one after the other: 377 pass, 2 fail (a shader file compiled by another compiler version, white 519 for 520).
- Preparing the pipelines for `v7e.pack`: 121 of 101,190 were new, half a minute.
- The full build begun 12:47 (e9b777be) was stopped at 12:59 and begun again with 4fc86083, for these fixes. No game drive yet; what they change in the picture and in speed is not known.

### 13:40: direct drawing with all ports, first drives; card compression; panel (fast-drive-short, night, 2.30 GHz, 720p to 1440p XeSS)

| lap | build | real fps | 1% | 0.1% | ms CPU a real frame | CPU W | GPU W |
|---|---|---|---|---|---|---|---|
| tat-1 ta1 | play build v7tq (full) | 37.2 | 24.1 | 16.9 | 465 | 101 | 120 |
| ddG-1 dd1 | v7df (full, 4fc86083) | 33.7 | 13.4 | 4.7 | 352 | 95 | 117 |
| ddH-2 dd1 | v7dq (quick, d5d5d792, v7g.pack) | 34.5 | 17.8 | 8.3 | 377 | 97 | 119 |
| ddI-1 dd1 | v7dq (quick, a32ab43f, v7g.pack) | 34.4 | 18.1 | 9.9 | 375 | 96 | 116 |

- One lap each. ddF-1: no lap (`script_camera_not_created`, the bench's own). ddH-1 (old quick build): spoiled by a compile of mine, not to be used. ddH-2 is marked contaminated by the bench (Windows' own work on the card up to 39% in some seconds; other programs 4-7% of the processor).
- **The card is the limit now**: 3D 83-97%, at under 120 W.
- **Format lists** (0a7e05a4): textures were made castable to their whole family; that takes the card's colour compression from 16-bit and single-channel formats (clear of 1280x720 rgba16f 26 us, without 4-6). Now only for what the title says. Log line "is wanted as": none in either drive. Switch `LARP_PC_FORMATS_ALL=1`.
- **Home layout** (same commit): COMMON unpacks a target every time, 20-38 us there and back; GENERIC_READ 5-9. Switch `LARP_PC_HOME=common`.
- **Announced clear colours** (same commit): no gain for colour in the bench, depth within noise. Switch `LARP_PC_CLEAR_VALUES=0`.
- **52 programs that trace rays** (d5d5d792): V7's hand-written ones look hit triangles up by address, which direct drawing does not serve: noughts. Pack `v7g.pack` leaves those 52 as in the pack below.
- Panel (a32ab43f): card load on AMD (driver's library), memory by use, megabytes a frame (24.6), pipelines made. Seen in shots\ddI.
- Sound (ddG trace, `sound_cost.py`): 601 ms a second = 17.8 ms a frame, 5% of the game's processor time; 415 of the 601 is decoding Opus.
- Rule from the owner, 13:30: quick builds judge every batch; a full build only when the quick one beats the best candidate.
- Benches: `what_other_formats_cost`, `what_clears_cost` (hustler-pc, ignored tests). Tool: `sound_cost.py <pack> <fps>`.

Next: the card. Clears, layouts between lists, ray-tracing builds a frame, unpacks (~96 a frame), Windows' work on the card while textures load.

### 14:00: the card's work per shader, play build beside direct drawing (laps gpC, 2.30 GHz, night, one each)

- `tac` 36.5 real fps, lows 26.9 / 21.7, 487 ms CPU, CPU 102 W, GPU 124 W; `ddc` (quick, 63840ed7) 34.2, 17.9 / 9.7, 376 ms, 97 W, 116 W.
- **Card working a frame: 19.8 ms (play build, plus 2.5 ms between lists) against 26.3 ms (direct).** Draws 6.5 / 9.1, compute 9.0 / 11.4 and more. Tool: `card_compare.py`.
- Both have 0 lists on compute queues. Shaders heavy in one and unnamed in the other: list in HANDOFF-START-HERE.md 2.2; cause open.
- 52 of V7's hand-written ray-tracing shaders are out of `v7g.pack` (they read the console's structure through a directory direct drawing lacks).
- 63840ed7: heaps for textures ahead of need, textures made by the loading threads. Bench: 1,200 textures 247 ms, of it about 205 ms for 43 heaps; in heaps that exist 25 to 43 ms with one
  thread, 9 to 10 with eight. One lap: no change of the lows.

### 14:45: CORRECTION of 14:00

The averages of 14:00 (19.8 against 26.3 ms of card work) were wrong: the play build's had loading screens in it. In the drive only: play build 24.9 ms of work and 2.5 without
work between lists; direct 26.3 and 2.9 (gpC), 24.5 and 6.0 (gpD). The shaders cost the same. The list of "extra" shaders was wrong too: the direct clock held 64 marks a list
(8048f4c7: 1,024, and it counts those that do not fit). gpD ddc: 32.9 real fps, lows 16.2 / 10.2, 388 ms CPU, 96 W, GPU 115 W (exit 3, one lap).

### 15:10: mapping wait chain, first repair measured (8240a1e1, quick build, lap ddJ, traced, run 20261226T170415Z-73035f13)

34.1 real fps, 1% 17.7, 0.1% 11.9, 386 ms CPU a real frame, CPU 97 W, GPU 111 W, 3D 92%. One lap (exit 3).
In the trace (13 s), before (ddH) and after (ddJ): the game's queue held by mappings 270 -> 84 ms; waits over 0.3 ms 70 -> 39; longest 22.2 -> 10.2 ms. Mapping calls in a lap 18,405 -> 11,363;
22,027 granules needed none. Holes of the main queue over 8 ms: 65 (830 ms) -> 56 (689 ms). Average fps and CPU: no change.
What is left in the holes: work handed in too late by the processor (1.57 ms a frame, before 1.06), no longer the mappings (0.21 ms, before 0.65).
Memory for the card in blocks: 79 heaps made in place of 620. Pictures not checked.

### 15:20: slots by texture (97c87ddd, quick build, lap ddK, traced, exit 0, run 20261226T171057Z-0a76a9e8)

33.4 real fps, **1% 20.6, 0.1% 16.2** (ddJ before it: 34.1, 17.7, 11.9; ddH/ddI: 34.5, 18, 8 to 10), 385 ms CPU a real frame, CPU 95 W, GPU 120 W, 3D 89%. One lap.
- `became_ours` looked through every slot there is each time the engine first copied into a texture: 192 us a call, up to 7 ms in a 30 ms window on a recording thread. Now a list for each
  texture: 0.8 us (bench `what_looking_costs`; test against the old way with 100,000 changes).
- Mappings held the main queue 92 ms in 13 s, but one single wait of 19.8 ms is left.
- `late_holes.py` (new) follows each late hand-in to its cause: the submitting thread waits for the render thread, that one for the slowest recording worker (`vodka::subrender::run_phases`,
  1,881 ms asleep there in the late holes of 13 s). The workers mostly run `Recorder::arguments` and `cell`.

### 15:35: low addresses taken first (d12a7ed0, quick build, ddM, three laps, no trace; runs 20261226T172243Z-560d16e1, 20261226T172423Z-143fbddf (exit 0), 20261226T172602Z-25392f24)

Real fps 35.3, 35.5, 35.8 (mean 35.5); 1% 19.6, 21.1, 20.0 (20.2); 0.1% 12.6, 16.3, 14.1 (14.3); CPU a real frame 374, 373, 366 ms (371); CPU 96 to 98 W; GPU 119 to 121 W; 3D 85 to 88%.
Laps 1 and 3 ended with exit 3. One frame of 55 ms in lap 3.
- **CORRECTION to 15:20:** the 0.1% low of 16.2 was one lap. ddL, the same code and a counter, gave 36.0 / 19.7 / 13.6. One lap's 0.1% low is worth about +-2. Use the means above.
- Found: the direct renderer had one of two states, by chance at each start. 97c87ddd's lap (ddK), ddI and gpD had only 512 MiB of low addresses (6,592 granules, all used), and copied about 1.6 million constants
  a lap back from the card's memory, 7 ms a real frame in the trace. The 512 MiB kept for the game's 32-bit heap (`xmem::reserve_low4g_cushion`) lay below 2 GiB then. ddH, ddJ, gpC and ddL had 1 GiB and no copies.
  So laps before d12a7ed0 can not be compared with each other without looking at "constants copied for a list" in the log.
- Now the renderer takes its 1 GiB first (`direct::reserve_low` in main.rs): 1024 MiB in 3 of 3 starts, 0 copies. The log says so at the start.

### 15:50: unchanged table entries stay (9600c88c, quick build)

ddN: a checking lap (dk2, LARP_PC_KEEP_CELLS=2), then two normal laps, all exit 0: runs 20261226T173249Z-f12fcddd, 20261226T173427Z-9e957cad, 20261226T173606Z-664be557.
- Normal laps: real fps 36.4, 36.0; 1% 22.2, 19.7; 0.1% 17.7, 13.7; CPU a real frame 362, 363 ms (d12a7ed0: 371, three laps); CPU 97 W; GPU 121 W; 3D 86 to 88%. One frame of 73.5 ms in the first.
- Checking lap: 77 million entries kept, none was another when looked up again. 63 in 100 entries stay; one table in ten is wholly the same.
- ddO, one traced lap (exit 3, 20261226T173804Z-84c2e908): 34.3 / 18.6 / 14.2, 374 ms with the trace on. `Recorder::arguments` with all it calls 54.9 -> 44.8 ms a frame against ddK
  (both reckoned at 35.5 fps; 6 to 7 ms of that is the constants read back from the card, gone since d12a7ed0; so this change is worth some 3 to 4).
- Three tests under `structures` fail with HUSTLER_D3D_DEBUG=1 (states of buffers for rays), on d12a7ed0 too. Without the checker all 18 recorder tests pass. Not looked into.
- Pictures not checked since 97c87ddd.


