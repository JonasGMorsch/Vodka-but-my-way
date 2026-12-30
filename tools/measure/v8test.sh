# 12/27: V8, tests of several packages, built as the play build is (this processor's instructions), then run at the same time. usage: bash v8test.sh [package...]   ALL=1: all cores
# 12/30: a build folder for each tree: cargo names the parts by their place INSIDE a tree and goes by file times, so two trees in one folder silently mix (vmain of 01:27 had 1.1.4's larp-shader).
. @WORK@/victory-cache/scripts/disk_guard.sh 8
cd ${TREE:-@WORK@/GTA6/PrivateBuildV8/source}; export CARGO_TARGET_DIR=@WORK@/GTA6/PrivateBuildV8/cache/target-v8$([ -z "$TREE" ] || echo "-$(basename "$TREE")") PATH="/c/Program Files/LLVM/bin:$PATH" CC_PREFER_CLANG_CL_OVER_MSVC=1 RUSTFLAGS="-C target-cpu=native" CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=line-tables-only CARGO_PROFILE_TEST_DEBUG=line-tables-only
J=2; L="py -3.11 @WORK@/victory-cache/scripts/lastcore.py"; [ "$ALL" = 1 ] && { J=34; L="nice -n 19"; }; O=@WORK@/victory-cache/logs/v8t; mkdir -p $O; p=""; for x in "${@:-larp-gpu}"; do p="$p -p $x"; done
$L cargo test --offline $p --lib --bins --no-run -j $J > $O/build.log 2>&1 || { echo "BUILD FAILED"; grep -A6 "^error" $O/build.log | head -60 | cut -c1-160; exit 1; }
echo "built $(date +%T)"; grep "Executable" $O/build.log | sed 's/.*Executable unittests \(.*\) (\(.*\))/\1|\2/' > $O/list.txt; root=$PWD
run() { d=$1; b=$2; n=$3; cd "$root/$d"; $L "$b" --skip energy --skip driver_threads::tests::a_thread_with --test-threads=2 $FILTER > $O/$n.log 2>&1; }
while IFS='|' read -r src exe; do n=$(basename "$exe" .exe); c=${n%-*}; c=${c//_/-}; d=crates/$c; [ -d "$d" ] || d=apps/larp; run "$d" "$(cygpath -m "$exe")" "$n" & done < $O/list.txt; wait
for f in $(cut -d'|' -f2 $O/list.txt | sed 's/.*[\\/]//; s/.exe$//'); do echo "== $f: $(grep '^test result' $O/$f.log | tail -1 | cut -c1-120)"; grep "\.\.\. FAILED" $O/$f.log | sort -u; done; date +%T
