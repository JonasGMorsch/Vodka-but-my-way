import json
from collections import Counter
d = json.load(open(r'@WORK@\victory-cache\logs\run136-timeline.txt', encoding='utf-8'))
evs = d['traceEvents'] if isinstance(d, dict) else d
uses = Counter()
samples = []
for e in evs:
    s = str(e.get('args', ''))
    if '0x988' in s or '0x97c' in s:
        n = (e.get('name') or '')[:50]
        uses[(e.get('ph'), n)] += 1
        if len(samples) < 6:
            samples.append((e.get('ph'), n, str(e.get('args'))[:200]))
print('uses of the two objects:')
for k, c in uses.most_common(10):
    print(' ', c, k)
print('samples:')
for s in samples:
    print(' ', s)
