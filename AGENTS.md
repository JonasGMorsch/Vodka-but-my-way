# Working on Vodka, but my way

This is a fork of Vodka Continued about speed. Claude reads this same guide through CLAUDE.md. For a local checkout, read `AGENTS.local.md` if present and keep its contents private.

**The conditions first.** We play and measure with the **Radeon native renderer**, FSR 4.1 performance to 3840x2160 and XeSS frame generation 2x: [docs/my-way/OUR-SETUP.md](docs/my-way/OUR-SETUP.md). **It is meant for every card that can run it** ([which](docs/improvement-loop/RADEON-NATIVE.md#which-card)): numbers from the usual (translating) renderer are not numbers of this fork's main path. `loop.ps1 check` says which one you have and what differs from ours; read it before the first flight.

**Building: with clang, always.** Parts of the program are C and C++. Without clang they get a slower compiler, the program still works, and people blame the code for what is a compiler problem. So:

- Build with **`play\build.ps1`** (`-Name x`, or `-Name x -Quick` to judge a change). It finds clang, builds as ours is built, and says `with clang` at the end. `-Show` tells what is missing.
- clang missing? **Ask the person, then `play\build.ps1 -Install`** (or `winget install LLVM.LLVM`). A plain `cargo build --release` on Windows stops without it, on purpose.
- **Never go around that:** no `VODKA_SLOW_C=1`, no `CC=cl`, no debug build to measure or to play. If you cannot get clang, say so and stop.
- Report a number only with: commit, quick or full, and *with clang*.

**You start with weeks of research done. Use it before you do anything new:**

1. [docs/my-way/LESSONS.md](docs/my-way/LESSONS.md): the mistakes already made, and what hangs an AMD card.
2. [docs/my-way/README.md](docs/my-way/README.md): the knowledge base, which page for which limit, and the open jobs.
3. [docs/improvement-loop/AGENT-GUIDE.md](docs/improvement-loop/AGENT-GUIDE.md): how to measure here. [SWITCHES.md](docs/improvement-loop/SWITCHES.md) and [FINDINGS.md](docs/improvement-loop/FINDINGS.md): is your idea in there already?
4. Search `docs/history` for the function, the switch or the symptom.

**What the person may ask, and where to begin**

| They say | You do |
|---|---|
| "make it faster on my PC" | the loop: `setup` (with `-Pack`, the native renderer's files), `check`, `noise`, `improve`. No code needed. Any card |
| "build it" | `play\build.ps1 -Show`, then `-Name <name>`. Always with clang (above). Details: [BUILD.md](docs/my-way/BUILD.md) |
| "use the native renderer", or a card that can and has no pack | `play\make-native.ps1 -Show`, then without `-Show`: [RADEON-NATIVE.md](docs/improvement-loop/RADEON-NATIVE.md) |
| "let me play" | [play/README.md](play/README.md). `manual.ps1 -Show` first, and tell them what will start |
| "switch to the best build" | [play/README.md](play/README.md#switch-to-a-better-build): numbers and a long drive first |
| "things are missing in the picture" | search the log for `a pipeline that will not draw`, then [SHADERS.md](docs/my-way/SHADERS.md) |
| "it stutters" | [WAIT-CHAIN.md](docs/improvement-loop/WAIT-CHAIN.md) |
| "send it to the project" | [CONTRIBUTE-BACK.md](docs/my-way/CONTRIBUTE-BACK.md): search, prepare, show, wait for their yes |

**What fits which card:** the processor work is for everybody. The graphics work was made and measured on AMD (RX 6800). **The native renderer is meant for everybody:** on an RTX 30 or newer and on Intel Arc begin with it too (`play\make-native.ps1` makes the files), tell the person that they may be the first there and to save, and report whatever comes out. Our settings may not fit another maker's card: measure each. Only cards it cannot run on (RX 5000 and older, RTX 20, GTX: [why](docs/improvement-loop/RADEON-NATIVE.md#which-card)) begin with the usual renderer.

**Which model:** the owner recommends Claude Opus 5.6 for development, and finds DeepSeek Flash 4.1 1214 enough for flag tuning and test runs. If you run tests only: follow the loop, write results down, and leave code alone. If a result surprises you, say so in place of explaining it away.

**Write down what you find,** the failures above all, in the page of its topic: what, why you expected it, numbers, card, processor, driver, date. That is how the next agent starts further along than you did.

**People test, agents write.** You may start the loop, read tables and fill in forms. Whether a picture is right, only the person in front of the screen can say: ask, and copy the answer. Never fill in for them what they saw, and never mark something as proven because the numbers are good. `cards.ps1` (which programs a family of cards gets from the start) refuses such entries.

## Working on the code

Make the problem reproducible and keep the change easy to review.

### Start with the goal

- Confirm the checkout, branch, local edits and requested outcome. Preserve existing changes and human authorship. Stop work on a paused goal. A status question alone does not change the goal.
- Read [CONTRIBUTING.md](CONTRIBUTING.md) before proposing a PR. Follow the [architecture map](docs/development/architecture.md) to the producer and every affected consumer. Prefer the smallest fix that covers the actual failure.
- Delegate independent implementation and verification in parallel when useful and allowed. Give each worker a distinct scope, checkout, constraints and concrete acceptance checks. The coordinator owns integration, decisions and final proof. Keep one owner for hardware, deployment and timing measurements.
- For a risky change, request a focused independent review. Resolve findings against the code and evidence. Stop on nits. Recheck only changed behavior and open findings. Three rounds normally suffice. Escalate a remaining blocker with its reproduction.
- Use [project skills](docs/development/agents.md) for recurring tasks. A skill name grants no extra permissions. Respect the user's scope for commits, remote actions, publishing and installs. Default to a human merge.

## Protect users and prove the change

- Keep personal settings, game files, private reports, dumps, saves and caches out of commits and packages. Use isolated fixtures. Never replace a running installation or interrupt a player's session.
- Check relevant paths in the launcher, command line, F10, configuration, localization and runtime. For graphics, compare online and offline preparation, driver behavior and fallbacks on NVIDIA RTX and AMD RX 6000+ with at least 8 GB VRAM. For input, verify both the displayed prompt and the emitted action.
- Run [focused checks](docs/development/testing.md). Report the observed result, untested hardware and any limitations. Keep regression tests for realistic or consequential failures. A build alone cannot establish gameplay behavior.
- Pair performance measurements with separate [visual checks](docs/development/performance.md). Keep scored runs capture-free, inspect matched reference, unchanged control and candidate frames, and inspect separate motion clips. Missing rendering, mismatched scenes or unexplained regressions disqualify a win. Require both credible speed and visual evidence before changing defaults.
- For [performance](docs/development/performance.md), compare like-for-like runs, include tails and document confounders. For shader or release work state [cache impact](docs/development/shader-cache.md). Use one normal warm-up for local playtests. Verify a separate warm restart for release.
- Use "the game" or "the title" in public prose. Do not expose local paths, private reports or unpublished build details.

## Make it faster on the PC you are on

- Asked for more fps, fewer stutters or less RAM? Follow the [improvement loop](docs/improvement-loop/AGENT-GUIDE.md): it starts the game, flies a fixed route, tries one change at a time and keeps what beats the noise.
- Build with `play\build.ps1`, with clang, or do not measure (see *Building* above).
- Search open and closed pull requests and issues before you propose anything. If it exists, add your measurements there.

## Command map

```text
python -I -B scripts/virage/compare-virage-runs.py A B --review review.json --json-out comparison.json
.\scripts\release-check.ps1 -Dist dist -Evidence release-input.json -JsonOut release.json
.\scripts\stage-playtest.ps1 -Package dist\vodka-continued-win64.zip -JsonOut playtest.json
```

## Pull requests

Follow the [PR template](.github/pull_request_template.md). Lead with the problem and provide verification. Credit upstream contributors and link the original work. End every PR with **AI Disclosure**. Name each model and harness that implemented the change, including code-writing delegates. Use reported execution metadata. Separate reviewers and omit a model used only to write the description from implementation credit. Never guess a model. State explicitly when no AI was used.
