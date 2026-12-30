import json
from collections import Counter, defaultdict
d = json.load(open(r'@WORK@\victory-cache\logs\run142-timeline.txt', encoding='utf-8'))
evs = d['traceEvents'] if isinstance(d, dict) else d
names = {}
for e in evs:
    if e.get('ph') == 'M' and e.get('name') == 'thread_name':
        names[e.get('tid')] = e.get('args', {}).get('name', '?')
print('total events:', len(evs))
subm = Counter()
for e in evs:
    n = e.get('name') or ''
    if 'ExecuteCommandLists' in n and 'title' in n:
        subm[e.get('tid')] += 1
print('submitter tids:', [(t, (names.get(t) or '')[:50], c) for t, c in subm.most_common(3)])
w = defaultdict(lambda: [0, 0])
for e in evs:
    if e.get('ph') == 'X' and e.get('name') == 'wait' and e.get('tid') in subm:
        a = e.get('args') or {}
        k = (a.get('what', '?'), str(a.get('at', ''))[:90])
        w[k][0] += e.get('dur', 0)
        w[k][1] += 1
print('submitter waits:')
for (what, at), (t, c) in sorted(w.items(), key=lambda x: -x[1][0])[:8]:
    print('  %d x%d %s | %s' % (t, c, what, at))
