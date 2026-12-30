# 12/27: a test or measurement of the direct renderer that uses the card. Only while nobody plays. usage: bash v8card.sh <filter> [more test options]
tasklist | grep -qi larp-134 && { echo "a game is open: not started"; exit 1; }
cd ${TREE:-@WORK@/GTA6/PrivateBuildV8/prs/direct}; eval "$(sed -n 3p @WORK@/victory-cache/scripts/v8test.sh | sed 's/^cd [^;]*;//')"
nice -n 10 cargo test --offline -p hustler-pc --lib -j ${J:-32} -- "$@" > @WORK@/victory-cache/logs/v8card.log 2>&1; r=$?
sed -n '/^running/,$p' @WORK@/victory-cache/logs/v8card.log | cut -c1-${CUT:-220}; [ $r = 0 ] || grep -A7 "^error" @WORK@/victory-cache/logs/v8card.log | head -30; exit $r
