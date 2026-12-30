# Flags audit 2026-12-02 (R283 base -> R286 clean base)

Tool: `scripts/keyaudit.py launch_rNN.ps1` lists every reader of each key (logs/keyaudit-r283.txt, keyaudit-r286.txt).
R286 = R283 behaviour with 9 keys removed; 50 keys left, every one has a reader. The launcher now clears EVERY
`VICTORY_*` in the process env first (the old hand list missed TITLE_SUBMIT_MERGE, INDIRECT_WINDOW and others).

## Removed (no behaviour change expected)
| Key | Was | Why removed |
|---|---|---|
| PORT_CONSTANTS_ORDER | 1 | no reader in the code (dead) |
| PORT_CONSTANTS_ORDER_ALONE | 0 | no reader (dead) |
| WIDE_BACK | 1 | default is already on (shadow.rs:1551, unset = on) |
| WIDE_WAKE | 0 | default is already off |
| SKIP_FAULTING | 1 | default is already on (pipeline.rs:566) |
| PORT_CBV | 0 | default is already off |
| TEXTURE_ROOM_PERCENT | 90 | default is 90 (resource.rs:1768) |
| WRITE_CENSUS | 1 | diagnostic counter in the askings path (watch.rs:2282), costs lane time |
| DSTORAGE_LOG | path | diagnostic streaming log, spawns a logging thread |

## Kept, deliberately NOT the default (each has run evidence)
PIPELINE_WAIT_MS=2000 (d500), CARD_STEPS=2 (d0), INDIRECT_BATCH=2 (d1), BURY_LAG=4 (d64), CARD_ROOM_FOR_TARGETS_MB=1024 (d3072),
MAP_THREADS=1 (d8), WINDOWS_BAR_PERCENT=90 (d80), WINDOWS_BAR_MB=4096 (d0 = off; R191/R200: 3072 lost), TITLE_PRIORITIES=0
(R196: transit 9.1 without), PIPELINE_SLOW=0, INPLACE=2 (d0), TEXTURE_STAGE_MS=16 (d250) + TEXTURE_CATCHUP=0 (R224 faces/loading),
CARD_BUFFERS_MIN_KB=64, AMBIENT=0.8, AMBIENT_AIR=1.5, JOIN_PARTS=8, CARD_AWAKE=1 (R198: 20.2 without).

## Kept, "off unless set" switches turned on
TEXTURE_NO_WAIT, ASK_REPEATS (counter only - candidate to drop next), FAULT_FILTER=2, MIMALLOC, TITLE_SUBMIT_MERGE, CARD_REHASH_RUNS,
JOIN_COPIES, INDIRECT_WINDOW, SHOW_AFTER, PORT_CONSTANTS/DESCRIPTORS/GUARD/JOURNAL, UPLOAD_AHEAD, THIN, WC_NO_BACK, WC_BAR=1,
RELAY_COPY, TEXTURE_ASIDE, MIRROR_FAST, MADE_LOCKS, POOL_SMALL, POOL_SECTIONS, NEUTRAL_EYES.

## Interactions checked (no key silently disables another in R286)
- RELAY=1 is NOT redundant: relay is on by default, but `relay_exact()` (host.rs:2950) is true only for unset/"2"; =1 forces stage 1 on purpose.
- SUBMIT_SPLIT needs relay_exact (RELAY unset/2) + RELAY_COPY + SEND_OWN + no QUEUE2: it can never engage with RELAY=1 (logs a warning). Not in base.
- WC_BAR=1 only applies to buffers >= the WC_NO_BACK cutoff: both are set, consistent.
- WINDOWS_BAR_MB (cap) + WINDOWS_BAR_PERCENT (room rule) work together, not against each other.
- NEUTRAL_EYES is cancelled by BVH_BUILDER (not set).

## The slowed-box window (uncore capped 1.6 GHz): 12/01 05:40 -> 12/02 01:10 = R267..R282
Runs before 05:40 (R260 ASK_HELPER, R263 WIDE_INLINE, R264/265 FILTER, R266 WIDE_FEW) were on the fast box and stand.
Judged on the slowed box: MIMALLOC (R271, banked -1.30 ms), TITLE_SUBMIT_MERGE (R273, banked -0.24), UPLOAD_POOL (R277, rejected
on separate runs 18.4 vs 18.0), all base runs R272-R282.

## Retest queue on the fixed box (chain_ab286.ps1, in-run A/B, each checks copies >= 10.5 GB/s first)
R287 MIMALLOC, R288 TITLE_SUBMIT_MERGE, R289 FAULT_FILTER, R290 ASK_SPREAD (never in base; R234 23.8), R291 MAP_THREADS (8 vs 1;
R203 mixed), R292 JOIN_PARTS (8 vs 1), R293 UPLOAD_AHEAD. Not A/B-able, needs plain run pair: UPLOAD_POOL.
Read each with `py scripts/ab_phases.py NNN`. Kill criterion: keep/flip only on paired median <= -0.4 ms (or >= +0.4 to drop).
