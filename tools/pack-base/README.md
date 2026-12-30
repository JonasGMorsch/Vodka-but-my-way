# The pack maker of Hustler AMD beta 7

**Not our work.** This is the part of [Hustler](https://git.gtahub.st/Macko/hustler-amd) that turns the game's own shaders into files for the native renderer: **by CoinTosser**, in the AMD version **by Macko** (beta 7, 24 December 2026), on top of VODKA by skuza and its contributors, and larp. GPL-3.0-or-later, see [LICENSE](LICENSE).

**Why it is here.** Our own pack maker refuses about 57 programs. Most of them trace rays and then look up the triangle that was hit. Our translation reads that from the console's structures, which the native renderer does not have; theirs reads it from the renderer's own. So this one makes the ground, and ours goes over it with all it can make. `play\make-native.ps1` builds and runs both; nobody has to find a second project any more.

**What was changed:** crates that the pack maker does not need were left out (the game library, the launcher, the older layer), the workspace file was cut down to match and builds without LTO, and one line in `crates/hustler-pc/src/render/translated.rs` marks programs that look up their triangles, after CoinTosser's own `packmake.rs`: without it 12 more programs are refused. Opus and libdeflate come from this repository's `third-party`.

It holds nothing of the game. `amd-choice.txt` is Macko's list of which translation to take for which program, by hash.

**Better idea, open:** teach our translator the same lookup (`emit/rayquery.rs` here, 1,285 lines, against 605 of ours). Then this folder can go.
