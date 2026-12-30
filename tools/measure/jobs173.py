import json
from collections import Counter
d = json.load(open(r'@WORK@\victory-cache\logs\run173-timeline.txt', encoding='utf-8'))
evs = d['traceEvents'] if isinstance(d, dict) else d
c = Counter()
for e in evs:
    n = (e.get('ph') == 'X' and e.get('name') or '')
    if n.startswith('the line:'):
        c[n] += 1
for k, v in c.most_common():
    print(v, k[:70])
