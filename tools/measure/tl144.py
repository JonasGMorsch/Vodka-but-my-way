import json
from collections import Counter
d = json.load(open(r'@WORK@\victory-cache\logs\run142-timeline.txt', encoding='utf-8'))
evs = d['traceEvents'] if isinstance(d, dict) else d
hits = Counter()
samples = []
for e in evs:
    s = str(e)
    if '0x988' in s or '0x97c' in s:
        n = (e.get('ph'), (e.get('name') or '')[:40])
        hits[n] += 1
        if len(samples) < 8 and e.get('ph') != 'X':
            samples.append((e.get('ph'), e.get('name'), str(e.get('args'))[:160]))
for k, c in hits.most_common(10):
    print(c, k)
print('--- non-X samples ---')
for s in samples:
    print(s)
