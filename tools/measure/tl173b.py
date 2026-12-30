import json
from collections import defaultdict
d = json.load(open(r'@WORK@\victory-cache\logs\run173-timeline.txt', encoding='utf-8'))
evs = d['traceEvents'] if isinstance(d, dict) else d
names = {}
for e in evs:
    if e.get('ph') == 'M' and e.get('name') == 'thread_name':
        names[e.get('tid')] = e.get('args', {}).get('name', '?')
# find submit worker tid
cand = defaultdict(int)
for e in evs:
    if e.get('ph') == 'X' and (e.get('name') or '').startswith('submit:'):
        cand[e.get('tid')] += 1
tid = max(cand, key=cand.get)
print('submit worker:', tid, (names.get(tid) or '')[:40], 'submit spans:', cand[tid])
agg = defaultdict(lambda: [0, 0])
for e in evs:
    if e.get('ph') == 'X' and e.get('tid') == tid:
        n = (e.get('name') or '')
        agg[n][0] += e.get('dur', 0)
        agg[n][1] += 1
tot = sum(v[0] for v in agg.values())
print('total worker span time: %.1f ms equivalent' % (tot / 1000.0))
for n, (t, c) in sorted(agg.items(), key=lambda x: -x[1][0])[:25]:
    print('  %8d us x%-4d  %s' % (t, c, n[:80]))
