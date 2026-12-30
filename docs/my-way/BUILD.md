# Building: quick to judge, full to play

A page an agent can follow. Replace `<work>` (your folder with the source), `<build>` (folder for build output) and `<game>` (folder you play from).
Test PC: 18 cores, 36 threads, 64 GB. All dates are 2026. For the normal release way and the tools you must install see
[the guide](../vodka-guide.md) and [testing.md](../development/testing.md).

## 1. Rules before you start

1. **Build from a committed state.** The compiler reads files while it works. If you go on editing the same folder, you get a mix. Best: a second checkout
   (`git worktree add <work>-build <commit>`).
2. **Never build beside a measured lap.** Beside a game that somebody plays: lowest priority and two cores only.
3. **Check free disk space.** Our output folders grew to 43 GB. `disk_guard.sh` stops a step that would leave too little.
4. **`target-cpu=native` is for your own PC only.** Such a program may crash at once on another processor.
5. **Not every test needs a build.** If the change has a switch, one build can test both sides.

## 2. clang, always

Two C libraries (Opus for sound, libdeflate for unpacking files) are faster when built with clang. **Without clang a release build on Windows stops.** Before 30 December it only printed a warning and gave a slower program, and people blamed the code.

**The short way, for people and agents:**

```powershell
cd play
.\build.ps1 -Install              # Rust, Visual C++ build tools, clang and the Windows SDK, if they are missing
.\build.ps1 -Name v1              # the full build, as ours. -Quick: to judge a change
```

It does what the sections below do by hand, and says `with clang` at the end. clang is found on `PATH` or where its installer puts it (`C:\Program Files\LLVM\bin`). `VODKA_SLOW_C=1` goes on without it; that is for machines that only check whether the code builds, never for a program somebody plays or measures.

What clang gives: Opus 10%, libdeflate 2 to 4%. In the game: 1,511 against 1,529 million clocks a frame (1.2%), fps the same (24 Dec, 4 drives each).
Our memory allocator built with clang (`CC_PREFER_CLANG_CL_OVER_MSVC=1`): no difference, costs nothing.

## 3. Quick build: to judge a batch of changes

```sh
cd <work>
export CARGO_TARGET_DIR=<build>/target-quick
export PATH="/c/Program Files/LLVM/bin:$PATH" CC_PREFER_CLANG_CL_OVER_MSVC=1
export RUSTFLAGS="-C target-cpu=native"
export CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
export CARGO_PROFILE_RELEASE_DEBUG=1 CARGO_INCREMENTAL=0
nice -n 19 cargo build --offline --release -p larp -j 34 > <build>/build.log 2>&1 ; echo "exit $?"
```

Script: `v8quick.sh`. Time here: 50 seconds when little changed, 2 to 2.5 minutes otherwise.
Set `-j` to your number of threads minus 2. Leave out `--offline` the first time, so that cargo can fetch the libraries.

## 4. Full build: to play

```sh
cd <work>
git status --porcelain            # must print nothing
export CARGO_TARGET_DIR=<build>/target-full
export PATH="/c/Program Files/LLVM/bin:$PATH" CC_PREFER_CLANG_CL_OVER_MSVC=1
export RUSTFLAGS="-C target-cpu=native"
export CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
nice -n 19 cargo build --offline --release -p larp -j 32 > <build>/build.log 2>&1 ; echo "exit $?"
```

Script: `v8full.sh <name>` (`ALL=1` for all cores). Result: `<build>/target-full/release/vodka.exe` and `vodka.pdb`. Copy both. **Keep the name `vodka.pdb`:** the program asks for
that name. We renamed it for a while and our traces had no function names.

| Setting | What it does |
|---|---|
| `LTO=fat` | the whole program is optimized as one piece. Most of that step runs on **one** thread |
| `CODEGEN_UNITS=1` | each library is compiled as one piece |
| `target-cpu=native` | uses all instructions of this processor |

Time here: 10 to 14 minutes on all cores, 10 to 25 minutes on two cores.

## 5. Quick against full

| | Quick | Full | Date |
|---|---|---|---|
| fps, 4K, native renderer, 3 laps | 33.27 | 33.63 | 27 Dec |
| 1% low | 27.0 | 28.5 | |
| CPU ms a frame | 406 | 389 | |

So:

- **Compare quick with quick, and full with full.** Never one with the other.
- A quick build judges a *batch*. Only what won gets a full build.
- A quick build makes some functions look dearer than they are (one: 141 against 107 ms). For the size of a function, trace a full build.

## 6. For other people

```powershell
powershell -File scripts\build-release.ps1        # see its help for the parameters
```

It builds with `-C target-cpu=x86-64-v3` (processors from about 2013 on) and removes the paths of your PC from the program. **Never hand out a build made with section 3 or 4.** It contains
your folder names and may not start elsewhere.

## 7. Tests

```sh
export RUSTFLAGS="-C target-cpu=native" CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=line-tables-only
cargo test --offline -p larp-gpu --lib -j 32
```

- Script for several packages at once: `v8test.sh larp-gpu larp-hle`. It leaves out one energy test and one test of driver threads that failed on our PC for reasons of its own.
- Tests with `--release` take the full build's settings and then need many minutes. Add `CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`.
- Tests of the native renderer (`-p hustler-pc`) share low addresses: run them with `-- --test-threads=1`.
- The project's own full check: `scripts/check.ps1`.
- `dev.sh` is our fastest way for "does it compile, do the tests pass": 128 pieces, incremental. Never play or measure with it.

## 8. PGO: last, not during development

PGO means: build once with counters, play, build again with what was counted.

**Do not use it while you still change code.** Each change moves functions, the counts no longer fit, and you compare two mixtures.

| When | Result |
|---|---|
| 17 Dec, standing still | 34.5 and 36.2 against 34.6 fps: no proof. CPU 5.5 W less in one pair |
| 23 Dec, drive, 960p | 75.9 against 74.8 pictures a second (generated ones included) |
| 24 Dec, 720p, thin LTO with PGO against an older source without | 38.5 against 37.9 fps |

**Then, on 25 Dec, we found that the counts had never reached our own code in some of these builds.** So the numbers above say little. The reasons, for when you do it:

1. Rust puts a hash of the source folder and of the settings into each function's name. Both builds need the **same folder, same `LTO`, same `CODEGEN_UNITS`, same target**.
2. The option `-no-pgo-warn-mismatch` hides exactly this error. Leave it out and count the warnings "no profile data available". `pgo_names.py` compares the names.
3. The game ends without the normal exit, so no counts are written. Build the first one with `--features pgo-flush`; it writes every 30 seconds.
4. Play the training like a real session. Standing at one place trains one place.
5. `build-release.ps1` warns: fat LTO with PGO can hang with the compiler version of this checkout. Our two very long builds (98 and 247 minutes) may be that.

Scripts: `pgo_full.ps1` (steps gen, drive, merge, use), `pgo_quick.ps1` (thin LTO, 10 minutes 22 seconds for the last step). A good PGO result for this code: **not measured**.

## 9. The linker

`lld-link` in place of Microsoft's linker: 39.0 against 39.05 fps. No gain; not used.

## 10. Keep the driver's shader cache

After a new program, the graphics driver may compile all shaders again. Here that is about 100,000 pipelines and up to 20 minutes.

- **AMD's driver remembers shaders by the name and path of the program.** 8 Dec: the *same* program under a new name compiled everything again for about 20 minutes.
- So keep **one fixed name and folder** for the program you play, and copy new builds over it. Later builds with unchanged shaders then started in seconds (4 to 21 s of preparation).
- Changed shaders are compiled again under any name.
- Test with switches, not with a new program for each idea.
- NVIDIA and Intel: not measured.

**More threads for compiling:** `LARP_PIPELINE_WORKERS` takes `low`, `medium`, `high`, `max` or a number up to 32. On our PC the default is 8; we use 32 for the first start. Each thread needs RAM; with 16 GB stay with the default.
During play `LARP_IN_WORLD_PIPELINE_WORKERS` (1 to 3) keeps new shaders from taking the frame's time.

## 11. After each build

- [ ] `exit 0`, **and** the file is newer than the start of the build. A script of ours once reported success and we tested the old program.
- [ ] No clang warning (section 2).
- [ ] Write down commit, settings, minutes, and `sha256sum vodka.exe`. Put the hash into every result.
- [ ] Tests pass (section 7).
- [ ] First start: no errors in the log; the switches you set are named there; wait until the shaders are done.
- [ ] Pictures: day and night, from the same places as before. A large gain is suspect until you saw the picture.
- [ ] Laps against the **best** build so far, in turns, on the same settings. Leave out the first lap. See [AGENT-GUIDE.md](../improvement-loop/AGENT-GUIDE.md).
- [ ] At least 3 minutes of driving in one piece, so that an autosave falls into it.
- [ ] Only then replace the program in `<game>`, and keep the last good one beside it.
- [ ] Delete the output of builds you do not need.

## 12. A build is a heavy test of your hardware

On 7 Dec our PC hung during a build after 3,848 corrected memory errors within a second. A corrected error is a warning. Look after a long build:

```powershell
Get-WinEvent -FilterHashtable @{LogName='System'; ProviderName='Microsoft-Windows-WHEA-Logger'; StartTime=(Get-Date).AddHours(-1)} -ErrorAction SilentlyContinue
```

No output is good. `larp_build_watched.ps1` stops the build at the first new error. If you see errors: remove overclocking or undervolting first, then test again.

`guard.py <normal seconds> <command>` runs any step and ends it when it takes far longer than normal or the log stops. It saves hours when an agent works alone.

## 13. Open ideas (estimates, not measured)

- PGO done right once at the end: a few percent of CPU time is usual for programs of this kind. Ours is unknown.
- `x86-64-v3` against `native` on newer processors: never compared. If it is level, one build could serve both.
- Whether AMD's cache survives a *changed* program under the old name was tested only by daily use, never in a clean test.
