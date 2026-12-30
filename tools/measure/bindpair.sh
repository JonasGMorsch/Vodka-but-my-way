# The bench of a table's list, the committed code against the working tree, turn by turn (12/26: two builds run minutes apart differ by 3% alone).
# usage: bindpair.sh [rounds]    Builds only what changed since the last call.
cd @WORK@/runners/vodka077v5 || exit 1; S=@WORK@/victory-cache/tools/bench; mkdir -p $S; E=target-dev-bench/release/examples/tablebench.exe; H=$(git rev-parse --short HEAD)
B=@WORK@/victory-cache/scripts/bindbench.sh
if [ ! -f $S/$H.exe ]; then
  P=$(mktemp); git diff --binary HEAD > $P; git apply -R --allow-empty $P 2>/dev/null; bash $B 0; cp $E $S/$H.exe; [ -s $P ] && { git apply $P || { echo "PUT BACK BY HAND: $P"; exit 1; }; }; rm -f $P
fi
bash $B 0 || exit 1; cp $E $S/tree.exe
for i in $(seq ${1:-3}); do for x in $H tree; do $S/$x.exe 2>&1 | sed "s/^a table/$x: a table/"; done; done | py -3.11 -c "
import sys,re,collections as C
d=C.defaultdict(list); w=C.defaultdict(set)
for l in sys.stdin:
    m=re.match(r'(\w+): a table of 9 \((.*?)\), (.*?): (\d+) ns at best.*words (\w+)',l)
    if m: d[m[2],m[3]].append((m[1],int(m[4]))); w[m[2]].add(m[5])
    elif 'panicked' in l: print(l)
for k,v in d.items():
    a=min(n for x,n in v if x=='$H'); b=min(n for x,n in v if x=='tree'); print('%-40s %-22s %5d -> %5d ns  %+5.1f%%  %s'%(*k,a,b,100*(b-a)/a,'same words' if len(w[k[0]])==1 else 'OTHER WORDS'))"
