# Everything about a new trace against an old one, all at once (12/26).
# usage: report.sh <old pack> <fps> <new pack> <fps> <regex of the function> <exe with its pdb, of the new pack>
cd @WORK@/victory-cache; T=$(mktemp -d)
py -3.11 scripts/two.py xperf/$1.pkl $2 xperf/$3.pkl $4 > $T/1 2>&1 &
py -3.11 scripts/tree.py xperf/$1.pkl $2 "$5" 0.3 3 > $T/2 2>&1 &
py -3.11 scripts/tree.py xperf/$3.pkl $4 "$5" 0.3 3 > $T/3 2>&1 &
py -3.11 scripts/src_lines.py xperf/$3.pkl $4 "$6" "$5" 25 > $T/4 2>&1 &
wait; cat $T/1; echo "== $1"; cat $T/2; echo "== $3"; cat $T/3; cut -c1-180 $T/4; rm -r $T
