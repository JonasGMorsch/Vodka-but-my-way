# 12/27: V8, compile check or tests. usage: bash v8.sh check [package...] | test <package> [filter]    (idle, last two cores while somebody plays; ALL=1: all cores)
. @WORK@/victory-cache/scripts/disk_guard.sh 6
cd @WORK@/GTA6/PrivateBuildV8/prs/direct; export CARGO_TARGET_DIR=@WORK@/GTA6/PrivateBuildV8/cache/target-direct PATH="/c/Program Files/LLVM/bin:$PATH" CC_PREFER_CLANG_CL_OVER_MSVC=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=line-tables-only CARGO_PROFILE_TEST_DEBUG=line-tables-only
J=2; L="py -3.11 @WORK@/victory-cache/scripts/lastcore.py"; [ "$ALL" = 1 ] && { J=34; L="nice -n 19"; }; w=$1; shift; O=@WORK@/victory-cache/logs/v8d-$w.log
T=""; [ "$TESTS" = 1 ] && T="--tests --bins"
if [ "$w" = check ]; then p=""; for x in "${@:-larp}"; do p="$p -p $x"; done; $L cargo check --offline $p $T -j $J > $O 2>&1; else x=$1; shift; $L cargo test --offline -p $x --lib -j $J -- "$@" > $O 2>&1; fi; r=$?
echo "errors: $(grep -c '^error' $O)"; grep '^error' $O | sort | uniq -c | sort -rn | head -40 | cut -c1-190; grep -A1 '^error' $O | grep -- '-->' | sed 's/:[0-9]*:[0-9]*$//' | sort | uniq -c | sort -rn | head; echo "exit $r $(date +%T)"; exit $r
