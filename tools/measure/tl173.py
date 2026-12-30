import json
from collections import defaultdict
d = json.load(open(r'@WORK@\victory-cache\logs\run173-timeline.txt', encoding='utf-8'))
evs = d['traceEvents'] if isinstance(d, dict) else d
print('total events:', len(evs))
names = {}
for e in evs:
    if e.get('ph') == 'M' and e.get('name') == 'thread_name':
        names[e.get('tid')] = e.get('args', {}).get('name', '?')
# find submit worker thread: spans named 'submit:*'
subm = defaultdict(lambda: [0, 0])
tids = set()
for e in evs:
    n = (e.get('name') or '')
    if e.get('ph') == 'X' and n.startswith('submit:'):
        tids.add(e.get('tid'))
        subm[n][0] += e.get('dur', 0)
        subm[n][1] += 1
print('submit-span tids:', [(t, (names.get(t) or '')[:40]) for t in tids])
tot = sum(v[0] for v in subm.values())
print('submit spans total dur:', tot)
for n, (t, c) in sorted(subm.items(), key=lambda x: -x[1][0])[:20]:
    print('  %8d us x%-4d  %s' % (t, c, n[:80]))
