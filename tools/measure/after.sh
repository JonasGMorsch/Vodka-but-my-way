# 12/27: waits until a line in a file says so, then runs the rest. usage: bash after.sh <file> <regex> <command...>
f=$1; r=$2; shift 2; until grep -qE "$r" "$f" 2>/dev/null; do sleep 5; done; sleep 4; exec "$@"
