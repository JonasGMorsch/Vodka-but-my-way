<!-- Target: skuza-oss/vodka main (v0.7.7), branch pr/shader-register-pressure. Title:
perf(shader): night GI 25 -> 42 fps (LARP_CSE_LOCAL defaults to bools on RDNA 2) + cut register spill of translated compute on Radeon (RDNA 2 measured) -->

## Headline: night GI, 24.8 -> 42 fps

At night the irradiance-cache shade pass (`a53a7977fe762268`, `indirect_light_probes
CS_IrradianceCache_Shade`) took **~16 ms a frame** on an RX 6800, against ~1 ms by day. It was not
spill: the program never spilled, and halving its registers changed nothing. The cause is the
translator's cross-block CSE sharing **lane booleans** (i1 `and`/`or`/`xor`, mostly the structurizer's
per-lane masks) between blocks. A new switch keeps them block-local:

| `LARP_CSE_LOCAL` | effect |
|---|---|
| unset | `bools` where RDNA 2 tuning is on, off otherwise |
| `bools` | i1 `and`/`or`/`xor` are recomputed in each block instead of shared across blocks |
| `handles` | `createHandleFromBinding`/`annotateHandle` likewise (no measurable gain) |
| `<kind>@<hash>,<hash>` | only in the programs listed (used to bisect) |
| `0` / `off` / `none` | turn it off explicitly |

It is a translator fact in the cache key, so changing it means one shader rebuild.

**Night spot (one save, standing still, 60 s, RX 6800, V5 build = v0.7.7 + this PR):**

| | fps | GI shade ms/frame | graphics queue ms/frame | CPU W / load / busiest thread |
|---|---|---|---|---|
| `LARP_CSE_LOCAL=off` (old default) | 24.8 | 15.9 | 37.0 | 114 W / 31 % / 62 % |
| a53 alone with `AggressiveRemat` profile | 36.5 | 1.75 | 23.4 | 130 W / 41 % / 74 % |
| `LARP_CSE_LOCAL=bools@a53a7977fe762268` | 36.3 | 1.77 | — | 133 W / 43 % / 71 % |
| `LARP_CSE_LOCAL=bools` (all programs, now the RDNA 2 default) | **42.1** | **0.29** | 18.9 | 143 W / 49 % / 77 % |

A one-hour drive through the city, night into morning, with `bools`: **37.9 fps median (28.1 before
on the same route type), GI shade median 0.21 / p90 0.41 / max 0.92 ms (was 1.4 / 14.2 / 23 ms),
frame p99 34 ms (was 46)**. The GPU is now mostly fed by the CPU: the Xeon sits at its 145 W limit
a quarter of the time. The tester saw no graphics problem anywhere on that drive.

Before (24.8 fps) and after (42 fps), same save and frame; pictures captured by the layer
(`LARP_CAPTURE`) in separate runs from the timed ones. Mean colour of wall, pillars, floor and ceiling
regions match within 1–3/255:

BEFORE_IMAGE

AFTER_IMAGE

**The GI verify pass (`5a51983c7d66607b`).** With `bools`, the verify pass
(`indirect_light_probes CS_IrradianceCache_ShadeVerify`) no longer shows up in `LARP_CARD_TIMES` at
the night spot (3 of 3 runs; the list goes down to 0.001 ms), and the shade pass is given far less
work. A bisect over the 11 GI programs `bools` changes pins it on **that one program alone**
(`bools@5a51983c7d66607b`: shade 13.1 -> 5.4 ms, 25.6 -> 33.1 fps). Both translations compile
cleanly (128 VGPRs, no spill) and are equivalent SSA: `bools` only keeps pure i1 `and`/`or`/`xor`
block-local instead of sharing them across blocks; dxsim runs of both forms agree (28/28 comparable
runs, 4 both stopped on the same unsupported wave op). Their AMD ISA differs (8423 vs 8375
instructions, 17 vs 29 backward branches), and the verify shader's end path is:
`error = ...; if (threshold <= error) { atomicAdd(counter); store invalid marker; }` (3 buffer
stores, 3 atomics; no texture stores). The baseline form on the AMD driver reports failures and makes
the game shade far more (`a53` ~13 ms); on NVIDIA the stock baseline translation measured by grosterr
is already cheap at night (`a53` 0.41 ms, `5a51` 0.29 ms at 1440p), consistent with few failures.
So the old translation is miscompiled by the AMD driver (the cross-block i1 CSE form, as hodenbaer
suspected), and `bools` produces the intended result. It is now the RDNA 2 default; `LARP_CSE_LOCAL=0`
still turns it off for comparison. The offline diff: `bools` changes the DXIL of 8,526 of 25,694
programs (5,429 pixel, 1,417 compute, 1,263 mesh, 417 vertex).

How it was found: per-program GPU time from `LARP_CARD_TIMES` named the pass; profile A/B runs
(`LARP_SHADER_PROFILES=a53a7977fe762268=<profile>`) showed only the two profiles without cross-block
CSE were fast; the DXIL diff between them was +958 `and`, +148 `or`, +132 `xor`, +424 `select`; the
switch then split booleans from handles. Every run loaded the same save copy, so place and in-game
time matched.

## What changed (register pressure)

**The problem.** The title's heaviest compute programs run on the console with modest register
counts: 49 VGPRs for the ray-activation pass, 112 for the local-light raymarch, 114 for the
irradiance-cache shade (a53a7977). Our translations of the same machine code, compiled again by the
Radeon driver, came out at the 256-VGPR ceiling and spilled to scratch memory: 52 of 2,682 compute
programs, 87.7 KB in total, 65 of them at 256. At 256 VGPRs only 4 wave32 waves fit per SIMD, and
every spill is a memory round trip. At night the irradiance-cache pass alone took 7-14 ms a frame.

**The change.** The control-flow shapes that make the driver's structurizer blow up live ranges are
fixed before the driver sees the DXIL, and RDNA 2 gets measured per-program choices:

| | default | source |
|---|---|---|
| loop tails (`LARP_LOOP_TAILS`): copy joins reached from several places inside a loop into each predecessor, growth capped at +25 % | native AMD | Aintor, [vodka-rdna #196](https://github.com/VGLALALA/vodka-rdna/pull/196), ported |
| loop exit (`LARP_LOOP_EXIT`, already here opt-in) | now on for RDNA 2 | Aintor, [vodka-rdna #159](https://github.com/VGLALALA/vodka-rdna/pull/159) |
| join edges (`LARP_JOIN_EDGES`) | unchanged (native AMD) | cool_fox (upstream larp), Aintor [vodka-rdna #164](https://github.com/VGLALALA/vodka-rdna/pull/164) |
| dead old values (`LARP_DEAD_OLD`): a guarded write whose kept lanes nothing reads takes the new value in every lane, so the old value does not stay live | RDNA 2, four programs (a53a7977, be14e72d, 17af15c4, 55679a05) | new here |
| `LARP_RDNA2_TUNING`: a 72-entry per-program profile table + fast float math + the dead-old list | RDNA 2 only | profiles from nerofrizzy's Whiskey v0.1.1; picks measured here |

`=0` turns each off, `=1` forces it on. `LARP_SHADER_PROFILES` and `LARP_AMD_FAST_FP` still win.
All are translator facts in the shader cache key, read only through `vendor.rs`.

Plus tooling so anyone can repeat this on their own card: `LARP_TRANSLATE_PROFILE` (translate
offline as a given GPU family), `scripts/shader-census/` (compiles every compute and pixel program
through RGA's DX12 back end, which is the installed driver, and reports VGPR/SGPR/scratch), and
[docs/development/shader-register-pressure.md](docs/development/shader-register-pressure.md): causes,
method, results, how to repeat on another family, and what is left.

**Scope.** This is a new default for a GPU family, so it needs a maintainer's agreement on scope.
The five pieces are independent; please take what fits and drop the rest. In particular the fast
math part overlaps #3953 (Neutralepflaume, 54 programs measured on an RX 6600) and #1157
(VGLALALA, NaN/Inf-safe subset): if you prefer either, `rdna2_tuning` can keep only the profile
table, and I will rebase.

**Credits.** Most of the control-flow work is not mine: loop tails and the loop exit are Aintor's,
join edges come from cool_fox through Aintor's port, the profiles from nerofrizzy's Whiskey, and the
fast-math history from VGLALALA's vodka-rdna and Neutralepflaume's measurements. I have no intention
of overstepping anyone's credit here. My part is measuring all of it together on RDNA 2,
finding what still spilled and why, picking and verifying the per-program table, and writing the
method down so it can be repeated. Please pick this PR apart however suits the repo: the goal is
GPU efficiency for the cards that need it most.

## How to verify

**Offline (no game running), RX 6800, driver 32.0.21045.35002, whole title, compute:**

| | programs spilling | total spill | at 256 VGPR |
|---|---|---|---|
| before | 52 | 87,712 B | 65 |
| loop tails + loop exit | 9 | 2,432 B | 2 |
| + join edges | 8 | 1,392 B | 1 |

Dead old values: the irradiance-cache pass goes 256 -> 162 VGPRs with them, and back to 256
without (everything else on). Its first version was wrong: one accumulator operand (`v_fmac`) was not
counted as a read, which showed in game as a red tint. The shadow test named the 24 wrong drops; after
the fix it matched byte for byte (105/0, 142/0, 202/0 SAME/DIFFERENT over three runs).

Profiles: the sum of waves per SIMD over the 65 heaviest goes 427 -> 482. Fast math cuts their
instructions by 29 % and, with re-picked profiles, gives 22 more programs a wave (a53a7977: 170 -> 162
VGPRs, 5 -> 6 waves). Pixel programs: none of 3,400 measured spill.
A build of this branch, on its defaults alone (no switches set, translated as RDNA 2), against
the tested build's environment switches: all 2,682 compute programs, 8 spill (1,328 B), 1 at 256
VGPRs (the ray-activation pass, 128 B); over the 64 heaviest the same 474 waves per SIMD, no spill,
16 programs within 14 VGPRs of the tested build and none in a different wave bucket.

```sh
GAME_DIR=... RGA=... PROFILE=amd-rdna2 scripts/shader-census/census_cs.sh after
LARP_LOOP_TAILS=0 LARP_LOOP_EXIT=0 LARP_JOIN_EDGES=0 LARP_RDNA2_TUNING=0 scripts/shader-census/census_cs.sh before
```

**Correctness in game.** Every profile entry was checked with a shadow test: the candidate and the
current translation run on the same bound inputs, and their output textures are compared byte for
byte (39,681 SAME and 0 DIFFERENT over 20 programs for the final table). Every program with any
difference, or that the test could not compare, was left out. Fast math cannot be checked by bytes
(rounding differs); one play session on the RX 6800 at GI medium showed no artifacts in shaded areas,
reflections on water and glass, or thin objects against the sky. That is one session on one card:
more eyes are needed.

**In game, RX 6800, Xeon E5 (Haswell-EP, 18 cores), heavy city spot at dusk from one save, camera
still, warm cache, XeSS FG 2x, one executable, environment only, alternating order, last 150 s of
210 s.** Rendered frames, not generated ones:

| | fps median, 3 runs each | frame ms p50 / p95 / p99 | graphics queue ms per frame | GPU W / load |
|---|---|---|---|---|
| A: all off, strict math | 28.6 (28.0, 28.6, 28.6) | 34.8 / 36.7 / 37.8 | 32.0 | 131 W / 97 % |
| B: shape fixes + profiles + dead old | 32.6 (32.3, 32.8, 32.6) | 30.4 / 33.0 / 34.1 | 27.0 | 127 W / 96 % |
| C: B + fast math | 34.7 (34.7, 34.6, 35.2) | 28.3 / 32.6 / 35.0 | 22.6 | 124 W / 94 % |

**+21 % fps and -30 % GPU time per frame.** No frame over 50 ms in any scored window. Process
commit and VRAM in use are unchanged within noise (23 GB / 10.9 GB). These runs used a v0.7.6-based
build carrying the same changes as switches; the v0.7.7 port is checked offline (above).

**Why fps grows less than GPU time falls.** With shader time down, the graphics queue now idles
6.2 ms a frame between command lists at this spot, so the frame is set by the CPU side of
submission. My CPU is an old Xeon at its power limit, and that caps these numbers. In darker,
heavier night scenes I still see around 22 fps, with the busiest thread under 70 %, so there is a
limit left that is neither shader time nor one saturated thread. That is the next thing to find,
and it is not part of this PR.

**Cache impact.** New translator facts and the RDNA 2 table change the cache key on native AMD
(all families get `loop_tails`, RDNA 2 gets the rest): one shader rebuild on first launch. NVIDIA,
Wine and Intel keys are unchanged. Loop tails grow the DXIL of the affected programs by up to 25 %;
the on-disk cache size was not measured.

**Checks run.** `cargo test -p larp-shader --lib` (303 passed, 7 ignored), `--test sources` (2),
`--test key` (10), `cargo test -p larp-gpu --lib vendor` (22, including the policy-boundary test),
`cargo test -p larp-gpu --test v072_cache_compat translation_inputs` (1), `cargo check -p larp`.
The five-profile translation digest tables were regenerated with the release manifest tooling
(25,904 programs; nvidia, amd, amd-rdna4 and amd-wine rows unchanged, amd-rdna2 refreshed).
VIrage was not run: I don't have the private suite.

## Help needed, and what is not covered

To RX 6600 owners and everyone on RDNA 2: this one is my Christmas gift to you. The RX 6000 cards
are the ones that need this most, and I hope it shows.

- **Other cards.** Only an RX 6800 was measured. All RDNA 2 cards share the register file and the
  compiler target, so the register counts should hold across the family, but fps, VRAM pressure on
  8 GB cards and visuals need checking on an RX 6600/6700. Reports from RDNA 3 and RDNA 4 are just as
  welcome: there only loop tails turn on by default, and the same census (`PROFILE=amd` /
  `amd-rdna4`) can tell whether the loop exit, a profile table or fast math would help there too.
  I hope this gets RDNA 3 and 4 better fast.
- **NVIDIA.** Nothing here changes NVIDIA's translation, and I have no NVIDIA card. The control-flow
  fixes may help any compiler that structurizes control flow, but someone with an RTX card has to
  measure it (Nsight or the driver's own statistics instead of RGA).
- **Not measured:** RAM and VRAM beyond the commit and VRAM numbers above, shader cache size on
  disk, first-launch compile time, 334 ray-query programs (need a DXR-capable compile path), about
  8,600 mid-size pixel programs, and motion or weather scenes for fast math.
- **What is left on spill:** the ray-activation pass is still at 256 VGPRs with 128 B of spill with everything on (the
  driver builds compare chains on first-lane reads that are not in our DXIL; its `rematonly` profile
  compiles to 0 B scratch with current defaults (256 VGPR, 101 SGPR, DXIL 123,180 B vs auto 128 B
  scratch, 102 SGPR, 129,984 B), but it stays off because buffer-only outputs cannot be shadow-tested
  and a dxsim compare hit its 100k-step cap on the first seed/group for both forms). Dead old values are on by default for four
  RDNA 2 programs: `a53a7977` has the in-game shadow test (202/202 dispatches the same); three more
  from the 64-heaviest sweep (`be14e72d`, `17af15c4`, `55679a05`) compared 32/32, 32/32 and 29/29
  same stores with dxsim and still need the in-game shadow test. The analysis is general
  (`LARP_DEAD_OLD=1` runs it everywhere), but every further program needs its own byte comparison
  before it can join the list. Per-program pass masks (two programs gain from turning off one pass)
  do not exist yet.
- **My limits.** I did this on one machine, with a Claude subscription that has usage limits, so
  some sweeps were cut short. The method is in the doc so others can carry it further.

## AI Disclosure

- Implementation: Claude Opus 5.5 via Claude Code
- Human verification: in-game visual checks (fast math session; one-hour night-to-morning drive with `LARP_CSE_LOCAL=bools`, no problems seen), RX 6800; positioning and saves for the heavy-spot and night-spot runs
