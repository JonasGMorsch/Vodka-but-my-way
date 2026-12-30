# V8: every fix of V5, V6 and V7 on Vodka Continued (12/27)

Rule (user, 12/27): Vodka Continued is the base. Each of our fixes goes in, unless theirs does the same or better; where both have one, numbers decide (off the game first, then drives after the play session).

## Main program (branch `v8/merge-v7`)
- 217 commits since the common start (330ec304, Vodka 0.9.2). Line by line (`victory-cache\scripts\ledger8.py`, table `logs\V8-LEDGER.tsv`): 24,004 lines of our own; **1,138 (5%) are in theirs already**; **23,888 (99.5%) are in V8**.
- The other 116 lines, each looked at: the loop that lands work sent ahead (theirs kept: same rule), tests that changed with the code, `default_on_flag` -> `enabled_by_default`, their residency priority for the game's heap (HIGH) in place of ours, map types in the texture queues. No fix lost.
- State: see V8-PLAN.md, "State".

## Both have a version: to be measured
| what | theirs | ours | in V8 now | how to measure |
|---|---|---|---|---|
| recording a draw (direct) | each step cheaper: one decoding of a view, values by a mask, words of a table by content | steps left out when nothing changed (cells, words, arguments), neighbouring draws joined | ours | recorder bench: theirs, ours, ours with their steps one by one |
| textures nobody shows (direct) | 128 MB kept | by the card, 1.5 GB of 16 | ours | drive: stutter, card memory |
| heaps of the card's memory (direct) | 1 MB, tile mappings batched by range | 32 MB, same memory for the same address, fewer mappings | ours | trace of mappings, longest frame |
| textures somebody waits for (direct) | put in front of the line (`Card::first`) | not held back by the pacing of finer ones (`Card::hurry`) | ours | texture waits in a drive |
| textures given up (direct) | used again for others of the same kind | made ahead, early, by several threads | ours | time in making textures |
| landing work sent ahead | `landable` + `take_landed` | `take_ready` | theirs | same rule |
| freed ray-tracing scratch | drained pools | large ones kept and made ahead | both | done |
| frame pacing | 2 fixes on top (start, after a load) | - | theirs; in direct drawing also with frame generation on (theirs: off then) | drives with PresentMon |

## Direct renderer (branch `v8/direct`, folder `prs\direct`; common start 31bbf880)
- Theirs has no FSR, no XeSS and no frame generation for AMD or Intel any more (DLSS, Reflex only). On an RX 6800 theirs has nothing to make the picture larger: ours stays.
- Ours whole: `recorder`, `layouts`, `screen`, `clock`, `files_card`. Left out of theirs there, to be looked at one by one: 41b1a987, 8bf02156, 64651c4f, 9e92fe1a, 563f991f, 6c653104, 495ef972, c848a037, c16dd49a, 445b6d10, 41e4719d, 79dd3603 (recorder, barriers), 5cb024cd, 55d7f3f5, 0c367166 (memory).
- Theirs in: views, buffers, mapper and heaps by range, given back, pages by word, pipelines (another try), pace with even steps.
- Of the engine itself theirs changes more than ours (`batches`, `beside`, `halves`, `latency`, `order`, `small`, `threads`): NOT in, to be read.

## 12/27 evening
- Direct drawing took from their recorder: a decoded view is used for its slot at once (c16dd49a, 495ef972). Theirs still out: 41b1a987, 8bf02156, 64651c4f, 9e92fe1a, 563f991f, 6c653104, c848a037.
- Main program took their `engine/beside.rs` (async compute with eight threads). On the RX 6800 kinds 0 and 1 cost 0.7 fps each; 11, 12, 14 gain. Off until the stack is measured.
- The lighting split into 3 and 4 parts was in the main program already (LarpCeption's work, not ours).
