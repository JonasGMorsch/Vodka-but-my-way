# 12/27: V8 to judge a batch by: optimized, no LTO, this processor. usage: bash v8quick.sh <name>   (tree prs/direct; all cores but two; ALL=0: the last two only). Result: PrivateBuildV6/bin/larp-134-<name>.exe
# 12/30: a build folder for each tree: cargo names the parts by their place INSIDE a tree and goes by file times, so two trees in one folder silently mix (vmain of 01:27 had 1.1.4's larp-shader).
. @WORK@/victory-cache/scripts/disk_guard.sh 5
N=$1; S=${TREE:-@WORK@/GTA6/PrivateBuildV8/prs/direct}; B=@WORK@/GTA6/PrivateBuildV6/bin; O=@WORK@/victory-cache/logs/v8-quick-$N.log; cd $S || exit 1
export CARGO_TARGET_DIR=@WORK@/GTA6/PrivateBuildV8/cache/target-quick-$(basename "$S") PATH="/c/Program Files/LLVM/bin:$PATH" CC_PREFER_CLANG_CL_OVER_MSVC=1 RUSTFLAGS="-C target-cpu=native" CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_DEBUG=1 CARGO_INCREMENTAL=0
J=${JOBS:-34}; L="nice -n 19"; [ "$ALL" = 0 ] && { J=2; L="py -3.11 @WORK@/victory-cache/scripts/lastcore.py"; }
[ -z "$(git status --porcelain)" ] || { echo "the tree is not committed"; exit 1; }
a=$SECONDS; $L cargo build --offline --release -p larp -j $J > $O 2>&1 || { grep -A8 "^error" $O | head -40; exit 1; }
X=$CARGO_TARGET_DIR/release/vodka; cp $X.exe $B/larp-134-$N.exe; cp $X.pdb $B/larp-134-$N.pdb 2>/dev/null; echo "$N from $(git log -1 --format=%h) in $((SECONDS-a)) s: $(sha256sum $B/larp-134-$N.exe | cut -c1-8 | tr a-f A-F)"; du -sh $CARGO_TARGET_DIR | cut -f1
