# Report 2026-12-17 — day work holds, night is the next wall

RX 6800 16 GB, Xeon E5-2696 v3 (18 cores / 36 threads), 1280x720 -> 2560x1440 with XeSS + XeSS frame
generation 2x, Series S profile. Numbers are rendered frames (presents), not generated ones.

## 1. Day: the register work holds

Same save, heavy city spot at dusk, camera still, 150 s windows, alternating order (V4 build, VODKA 0.7.6 base):

| config | fps median | frame ms p50 / p95 / p99 | graphics queue ms/frame | GI shader a53a7977 ms/frame | GPU |
|---|---|---|---|---|---|
| A: none of the register work | 28.6 | 34.8 / 36.7 / 37.8 | 32.0 | 3.9 | 131 W, 97 % |
| B: loop passes + profiles + dead-old | 32.6 | 30.4 / 33.0 / 34.1 | 27.0 | 1.4 | 127 W |
| C: B + fast float math (the PR) | **34.7** | 28.3 / 32.6 / 35.0 | **22.6** | **0.9** | 124 W, 94 % |

+21 % fps, -29 % GPU work per frame, less power. Offline: spill on the 65 heaviest compute programs
85 KB -> 0, the GI shader 256 -> 162 VGPRs (4 -> 6 waves).

V5 (VODKA 0.7.7 + both PRs, PGO) at the same spot, 60 s windows:

| exe | fps | GPU | CPU package | CPU load | busiest thread |
|---|---|---|---|---|---|
| PGO | 34.5 / 36.2 | 126 W, 92-96 % | **145 W** | **56 %** | 81 % |
| no PGO | 34.6 | 124 W, 94 % | 152 W | 60 % | 82 % |

PGO: ~6 W and ~3.5 points less CPU at the same fps (one valid no-PGO run, so a lead, not proof). The spot
is GPU-bound, so PGO cannot show as fps there.

## 2. Night: what we missed

Your V5 play session 23:03-23:43 (night, walking and fast driving), whole session:

| | |
|---|---|
| fps median | 28.1 (min 13.3) |
| frame ms p50 / p95 / p99 | 35.1 / 41.6 / 46.1 |
| graphics queue | 29.3 ms/frame on average; 48-55 ms in the worst 5 s windows (16.8-19.5 fps) |
| GPU idle gaps | 6.5 ms/frame, of which **CPU late 0.4 ms**; the rest is the GPU waiting between its own queues |
| GPU | 149 W, 95 % busy, hotspot 78 C |
| CPU | 124 W, 37 % load, busiest thread 70 %, package 70 C |
| RAM / VRAM | 32.9 GB / ~11.7 GB |

**The CPU is not the limit at night**: submissions arrive in time, the GPU is 95 % busy. The limit is GPU work.

### Where the GPU time goes (card times, per shader)

GI shader `a53a7977` (irradiance-cache shade pass) per 5 s window over the session: **median 1.4 ms,
p90 14.2 ms, max 23.0 ms**. It is the top cost in every one of the 8 worst windows.

| shader | what | heaviest 20 % of windows | lighter half |
|---|---|---|---|
| compute `a53a7977fe762268` | GI irradiance-cache shade | **14.3 ms** | 9.0 ms |
| draw `e732a8b4bea4c0dd` + `456f02b52910aabc` | depth-of-field composite (VS_TileGridDefaultPass) | 4.1 | 3.6 |
| compute `2fe078146e7045ff` | (unnamed; grows with speed) | 1.9 (up to 6.1) | 0.85 |
| compute `5a51983c7d66607b` | | 1.2 | 1.1 |
| compute `6d7fe7745ab9c6d8` | | 0.8 | 0.3 |

Day vs night for the GI shader: ~0.9 ms at the dusk test spot, 4 ms median in the 17:20 evening session,
14-23 ms when it is dark and you drive fast. Same pattern on the V4 build, so not a V5 regression.
Likely cause: at night more lights feed the irradiance cache, and fast movement makes it shade more new
cache entries per frame. Hitches: no shader-compile stalls (pipeline waits 0); the 1.5 s and 1.1 s ones
were at world load.

Also seen: a fully black shaded wall at the test spot (screenshot `bugs\20261217-black-shade-v5-abpgo.webp`),
seen before on original VODKA. Global illumination is set to "default", which is known to go black on the
RX 6800; check at GI medium first.

## 3. Next: V6 on vodka-rdna

Cloned `VGLALALA/vodka-rdna` (v1.4.2-pre.3 + 4, released 12/17) to `runners\vodka-rdna-v6`. Notes:
- It forked from upstream VODKA around v0.6.1 and has 221 commits of its own: it does not carry
  upstream 0.7.x, so our register PR (written on 0.7.7) needs a port, not a cherry-pick.
- It already has fast math and join-edge switches, the loop work came from it, and it has a fast path for
  the depth-of-field composite draw (`zero_gs_rect`, the 4.2 ms draw above), plus names for the
  irradiance-cache shaders.
- Plan: run its release as-is at the night spot (own folder and cache, save backed up), compare per-shader
  times with V5; then port the register work and build it the V5 way (native, PGO).

Night work list, by GPU time it can save:
1. GI shader `a53a7977` at night (14-23 ms): find what makes it grow (dispatch size, lights per probe,
   cache misses while driving); registers alone did not fix the night case.
2. Depth-of-field composite (4.2 ms every frame): vodka-rdna's fast path.
3. `2fe078146e7045ff` (grows with speed).
4. The 3.9 ms of "sent, not begun" GPU idle per frame (queue waits between graphics and compute/copy).
