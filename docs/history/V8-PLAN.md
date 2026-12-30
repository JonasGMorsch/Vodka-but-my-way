# V8: what comes over, in which order

Base: 8d539d40 (their main, release 1.1.2). It has 0.9.2 (330ec304) in its history, the same point V7 stands on: since then 394 commits of theirs, 217 of ours.

**Trial merges, 12/27 (no file changed):**
- main program: 28 files clash, about 86 places (`larp-gpu` 22 files; `host.rs` 19 places, `draw.rs` 8, `rt.rs` 7)
- native renderer (ours `crates/hustler-pc`, theirs `native/crates/hustler-pc`; common start 31bbf880): 58 files, 134 places (`recorder.rs` 39, `layouts.rs` 17, `files_card.rs` 12)

**Order**
1. V8 as it is theirs: builds, runs, measured (the comparison of `runners\compare` answers this too).
2. All of V7 merged into the main program (branch `v8/merge-v7`), direct drawing in it but off (`LARP_DIRECT`), so the older renderer, stable in play, is what runs. All 28 files solved on 12/27 and the library compiles; next: tests, then the full build. Then test, build: the first V8 to play. `v8/main` moves only when it builds and its tests pass.
3. The native renderer on the RX 6000, off by default: ours over theirs, in groups: Radeon faults; uploads; memory ahead and mappings; ray structures; joined draws; sorted draws last.
   **Not into play before the lost card (six times on 12/27, all with direct drawing) and the dark squares are understood.**
   Direct drawing also lacks the adaptive frame pacing of the older renderer (`frame/framepace.rs`): to be measured, then given to it.
4. Every group that holds on THEIR code becomes a PR.

**PRs, in order**
| branch | what | state |
|---|---|---|
| `pr/native-radeon-queries` 501ea9b6 | answers to queries reach the game on Radeon | on their code, compiles by itself; card tests to come |
| `pr/native-empty-constants` 1a3ea2d9 | a view of no constants reads as zeros on Radeon | the same |
| next | comparison of two settings in one start, for their VIrage scripts | script in V7 |
| next | only new bytes of the frame's data; of buffers written again | needs their yes first |

---

# State, 2026-12-27 19:05 (the table above is history)

**Base now: 1.1.3** (0 commits behind at 18:36). Working branch: `v8/next` (folder `prs\direct`). It holds all of V7, their 1.1.3 whole, and these open pull requests of theirs for tests: 594, 550, 508, 626, 627, 628, 38, 39, 614, 387. Not 390 (ours does the same), not 385 yet (1,868 lines, meets our own streaming).

**Tests:** program 360, game 109, GPU layer 3,154: all pass. Direct drawing with the card: 376 of 379; the three left are not from V8 (another dxc, sizes of the frames' data, 519 for 520).

**The lost card is understood in one place, and cured:** a read where no memory is stops an RX 6800 (`crates\hustler-pc\src\render\unmapped_side.rs`). Cure 7e1f103c + ea42c1cb. Not proven that it was behind all six sessions: only long play shows that.

| PR branch (worktree `prs\native`) | commit | tests on the RX 6800 |
|---|---|---|
| `pr/native-radeon-reads-without-memory` | e03c3780 | theirs: card lost; with it 333 of 335 |
| `pr/native-radeon-queries` | on 1.1.3 | on top of the first: 334 of 335 together with the next |
| `pr/native-empty-constants` | on 1.1.3 | the same |
| `pr/native-empty-written-views` | c8726608 | 14 of 14 view tests |

Nothing is posted. Texts: `@WORK@\runners\PR-DRAFT-vodka-continued.md`.

**Speed, 4K, direct drawing:** V8 33.4 fps, V7 33.4. **1440p, translating:** V8 37.6, V7 37.8, but V8 has one or two frames over 50 ms a lap that V7 has not: open (`v8as`, `v8ag` test the smooth lamp shadows and the present gate; PR 614 aims at it).

**Next:** cache folders into V8 (v8_standalone.py, then `swap`); drive v8c; long run of direct drawing for the cure; the frames over 50 ms; comparison with Vodka Continued's own 1.1.3.

**Scripts** (`victory-cache\scripts`): `v8quick.sh <name>` (1 to 3 min), `v8test.sh`, `v8card.sh <filter>` (tests with the card), `v8native.sh <package> [filter]` (their code, for PR branches), `v8full.sh <name>`, `peek.py <tag>`. Leave half a minute between tests that lose the card: Windows stops the PC after five in a minute.
