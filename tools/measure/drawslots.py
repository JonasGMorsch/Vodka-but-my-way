"""Slots of a draw: py -I drawslots.py <ops.txt> <substring of the draw line> [nth=1]
Prints the draw line head and its texture/sampler slot lines (ours: '~slot' lines; guest: tables [...] entries)."""
import sys, re
ops, key = sys.argv[1], sys.argv[2]
nth = int(sys.argv[3]) if len(sys.argv) > 3 else 1
lines = open(ops, encoding='utf-8', errors='replace').read().split('\n')
recs, cur = [], []
for l in lines:
    if re.match(r'^\d+ list 0x[0-9a-f]+ ', l):
        if cur: recs.append(cur)
        cur = [l]
    else:
        cur.append(l)
if cur: recs.append(cur)
hits = [r for r in recs if key in r[0]]
print(f'{len(hits)} draws match')
draw = hits[nth - 1]
text = '\n'.join(draw)
print(draw[0][:300])
for m in re.finditer(r'~slot[^\n]*', text):
    print(m.group(0)[:460])
for m in re.finditer(r'"([0-9a-f]{16} (?:Srv|Sampler)[^"]*)"', text):
    print(m.group(1)[:300])
