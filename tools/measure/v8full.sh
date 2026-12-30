# 12/27: V8 as it is played: fat LTO, one unit, this processor, no PGO. usage: bash v8full.sh <name>   (idle, last two cores while somebody plays; ALL=1: all cores but four). Result: PrivateBuildV8/bin/<name>.exe
. @WORK@/victory-cache/scripts/disk_guard.sh 3
N=$1; S=${TREE:-@WORK@/GTA6/PrivateBuildV8/source}; B=@WORK@/GTA6/PrivateBuildV8/bin; O=@WORK@/victory-cache/logs/v8-full-$N.log; cd $S || exit 1
export CARGO_TARGET_DIR=@WORK@/GTA6/PrivateBuildV8/cache/target-full PATH="/c/Program Files/LLVM/bin:$PATH" CC_PREFER_CLANG_CL_OVER_MSVC=1 RUSTFLAGS="-C target-cpu=native" CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
J=2; L="py -3.11 @WORK@/victory-cache/scripts/lastcore.py"; [ "$ALL" = 1 ] && { J=32; L="nice -n 19"; }
[ -z "$(git status --porcelain)" ] || { echo "the tree is not committed"; exit 1; }
a=$SECONDS; $L cargo build --offline --release -p larp -j $J > $O 2>&1 || { grep -A8 "^error" $O | head -40; exit 1; }
X=$CARGO_TARGET_DIR/release/vodka.exe; cp $X $B/$N.exe; cp ${X%.exe}.pdb $B/$N.pdb 2>/dev/null; echo "$N from $(git log -1 --format=%h) in $(((SECONDS-a)/60)) min: $(sha256sum $B/$N.exe | cut -c1-8 | tr a-f A-F), $(($(stat -c %s $B/$N.exe)>>20)) MB"
