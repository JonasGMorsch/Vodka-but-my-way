# 12/27: tests of Vodka Continued's own native/ renderer, for our PR branches (worktree prs/native). usage: bash v8native.sh <package> [filter] [test options]   Tests with the card only while nobody plays.
. @WORK@/victory-cache/scripts/disk_guard.sh 6
tasklist | grep -qi larp-134 && { echo "a game is open: not started"; exit 1; }
cd @WORK@/GTA6/PrivateBuildV8/prs/native/native || exit 1; eval "$(sed -n 3p @WORK@/victory-cache/scripts/v8test.sh | sed 's/^cd [^;]*;//')"; export CARGO_TARGET_DIR=@WORK@/GTA6/PrivateBuildV8/cache/target-native
p=$1; shift; O=@WORK@/victory-cache/logs/v8native.log
nice -n 10 cargo test --offline -p $p --lib -j ${J:-32} -- "$@" > $O 2>&1; r=$?
grep -E "^test .*FAILED|^test result|panicked at|^error" -A3 $O | head -60 | cut -c1-240; echo "exit $r on $(git log -1 --format='%h %s' | cut -c1-90) $(date +%T)"; exit $r
