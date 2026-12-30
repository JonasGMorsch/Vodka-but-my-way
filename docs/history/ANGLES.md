# Angles to act on — ranked by expected impact (living list, update after every finding)

Started 2026-12-01. Top = most impact per hour of our time. Evidence pointers in brackets.

> GPU-side work on revictory-next (FG async, registers, wave size, RGP tools) lives in `GPU-NOTES-NEXT.md`.

## 0. PRISON fps = the submit lane (user 12/01: "submit may still be the biggest problem") — ACTIVE
R256: prison 23.1, prep 31.8 of 43 ms, card idle most of the frame, ~13 submissions queued behind the lane.
Frame-line "copies 10.3 ms / 17.5 MB" is NOT bytes: bench_bar shows CPU->card (BAR) writes at 10 GB/s, so
the bytes are ~1.7 ms; the rest is asking the write watch (ask_ahead/ask_once), nothing_new checks, waking
6 wide workers + tail wait — all serial on victory-submit under the one `submitted` lock.
Plan: (1) prof257 = fresh lane profile on the current binary (R257 running); (2) design a pre-lane stage
that does find-what-changed + refresh for queued submissions while the lane executes the previous one
(the queue holds ~13, so there is time); (3) A/B it with VICTORY_AB in one run.
Target: lane ~16 ms for 60 fps (-15 ms).
prof259 lane split (32.7 ms CPU/frame, 45% kernel): GetWriteWatch ~6, wide wake+tail ~4.3, Host::submit self 5.3,
safe_copy 1.9, prelude 1.5, card_record 1.1, fill 0.9, stale 0.85, exec_step 0.8, nothing_new 0.7, detach ~1.2, heap allocs ~1.6, D3DKMT ~1.3.
DEAD (R260/R261): a helper thread asking the write watch beside the lane - the kernel serializes GetWriteWatch per
process, so per-MB cost doubles; only asking LESS can cut those ~6 ms. Next: wide wake/tail (~4.3), submit self (5.3).
12/01 late results: A/B validated (R262 probe +48 ms). WIDE inline DEAD (R263 +5.5). Journal lock split: no target (0 waits).
Fault filter v4: census = distinct asked ~409 MB/pass, filtered 271, in-place 120 (cannot protect), warm 17, fit 0 ->
NOT capped; skip -0.60 ms/40 pairs -> bank FAULT_FILTER=2. Next asking lever: the ~3x repeats (1270 MB asked/frame
over 409 MB distinct) - why ASK_REUSE (R247) did not cut them. R266 WIDE_FEW (wake <=3 workers) DEAD (+0.40/36 pairs).

## 1. Streaming completion chain (transit fps + pop-in) — ACTIVE
Slow transit = the title stops feeding frames: title waits ~1 ms at presents (fast: ~31), our
submission line ~5 (fast ~14), card idle 80-105 ms/frame (fast 39-50). Per-frame title CPU is the same.
Chain found in tprof254 (slow transit): **title-presenter** waits 71% on **title-streamer**, which spends
74% of its CPU in a SleepEx poll loop on a DirectStorage status entry (our dstorage.rs: "the title polls
entry 0 in a Sleep(1) loop"). Status entries are written IN ORDER: only once every earlier read of that
queue is done (head-of-line). dstorage workers: 36 threads, ~1 core total, zlib inflate 46% + BCPack 27%,
89% idle → not saturated in total, but ONE big request inflates on ONE worker and the title waits for it.
guest (ProjectLeonida) d216 timeline found the same: at 280 s "DirectStorage's inflating thread 11.2 ms +
the title's Sleeps 10.6 ms" of the frame's chain.
- R255 (fast transit 18.5, env changed mid-run): per-worker decode zlib ~160-195 MB/s, BCPack BC1 ~19, BC7 ~9-10 MB/s;
  a 4 MB BC7 texture 321-389 ms on ONE worker -> everything after it on that queue waits (in-order status).
  Title sees a written status p90 ~33-42 ms after (polls ~once a frame).
  One BCPack stream is serial (interleaved rANS lanes, fixed schedule; blocks reference the last 256),
  so splitting one texture across workers needs the 'split input per lane' decoder (bcpack.rs:414 note). 
- Was: R255 with VICTORY_DSTORAGE_LOG (per-request enqueue/submit/start/done, status written, title saw it)
  → `scripts\dslat.py 255`. Need one fast + one slow transit to compare latencies.
- Fix candidates (A/B each): (a) split big zlib/BCPack requests across workers or run the biggest first;
  (b) wake the poller when a status entry is written instead of its 1 ms timer (serve SleepEx);
  (c) staging floor / worker count only if the log shows queueing.

## 2. BC7 BCPack decode was WRONG (R256: fix in, flicker REMAINS -> not the flicker cause) (73% of blocks) + decoder speed — PORTED, needs build + run
guest findings.md:994 (after trustno1-coder/VIctory-NVIDIA f9de61c5): the BC7 dictionary's word after the
widths is pixel 0's index; ours skipped it → 2.1M of 2.87M blocks of 381 title BC7 streams wrong (checked
against Microsoft's BCPack.dll). Likely our long-standing random texture flicker. Their bcpack.rs also
rewrites the decoder with 8-bytes-at-a-time (SWAR) tricks (BCPack = ~27% of dstorage CPU).
Bench (release, this Xeon): BC7 23.7 MB/s (in-game old ~10), BC7 post-stage 2.4-2.9x, BC1-5 1.1-1.3x.
Ported 12/01 verbatim (names changed), `cargo test -p victory-formats bcpack` 16/16 ok; backup
`backups\bcpack.rs.pre-bc7fix`. Tables file byte-identical. Next: release build when GPU free, run, user
checks texture flicker.

## 3. Lane (victory-submit) sets the PRISON frame (~39 of ~41 ms) — parallelize preparation
In prison the lane is the wall (RUN_LOG 309-311). Planned work: parallel preparation (THIN / list threads),
port pieces from guest (they have list-ahead split, texture queue by due frame: list ahead 4.64→3.40 ms).
Big for prison fps; does not explain transit.

## 4. Title audio thread: software Opus decode inline — async worker
**title-audio** 90.6% busy, 48% of it our Opus decoder, run synchronously inside XApuEnqueueCommand
(apu.rs: "decode each command when it is queued"). The console decodes on APU hardware. The API already
supports async (XApuDequeueResult returns PENDING_RESULTS). Fix: decode on a worker pool, keep per-stream
order, signal the event when done. guest has the same synchronous code (no fix to take). Not yet proven
to gate the frame (audio thread talks to its own island), but it is a saturated title thread.
No PC hardware for Opus; a CPU worker is the "hardware" here.

## 5. Title job workers: 19-29% of their CPU in the kernel on sync calls
Title call sites into KernelBase SleepEx / WaitForSingleObjectEx / SetEvent (NOT page faults — corrected).
SleepEx is NOT served by our sleep module (only Sleep), so SLEEP_ZERO/SLEEP_WAKE never apply to it.
Fix: serve SleepEx (keep alertable semantics) with the same backoff; A/B.

## 6. Environment: VRAM headroom / CPU clocks
12/01: power plan Ultimate Performance (user), Edge/apps closed (~1 GB VRAM back). R255 straddles the
change → not comparable; from R256 on this is the environment. Watch "waiting for memory"/texture room lines.

## 7. Longer term: real hardware offload
BCPack → GPU compute decode (textures land on the card anyway); zlib stays CPU. Audio stays CPU (worker).

## Parked
- Fault filter: see section 0 (cap explained 12/01).
- Relay: see AGENTS relay ledger.
