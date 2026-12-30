import json
from collections import Counter
d = json.load(open(r'@WORK@\victory-cache\logs\run136-timeline.txt', encoding='utf-8'))
evs = d['traceEvents'] if isinstance(d, dict) else d
objs = Counter()
fences = Counter()
n = 0
for e in evs:
    if e.get('ph') != 'X' or e.get('name') != 'wait' or e.get('tid') != 38784:
        continue
    a = e.get('args') or {}
    if '+0x56a0d' not in str(a.get('at', '')):
        continue
    n += 1
    objs[a.get('object')] += 1
    fences[a.get('fence')] += 1
print('submitter 0x56a0d waits:', n)
print('objects:', dict(objs))
print('fences:', dict(fences))
