import json
from collections import Counter
d = json.load(open(r'@WORK@\victory-cache\logs\run142-timeline.txt', encoding='utf-8'))
evs = d['traceEvents'] if isinstance(d, dict) else d
names = {}
for e in evs:
    if e.get('ph') == 'M' and e.get('name') == 'thread_name':
        names[e.get('tid')] = e.get('args', {}).get('name', '?')
def tname(t):
    n = names.get(t, '?')
    return 'TITLE' if n.startswith('victory-image') else n[:40]
waits = [e for e in evs if e.get('ph') == 'X' and e.get('name') == 'wait' and e.get('tid') == 39064 and '+0x56a0d' in str((e.get('args') or {}).get('at', ''))]
print('title submitter waits:', len(waits))
dur = sorted(e.get('dur', 0) for e in waits)
print('dur min/med/max:', dur[0], dur[len(dur)//2], dur[-1])
overlap = Counter()
for w in waits[:40]:
    s, e_ = w.get('ts', 0), w.get('ts', 0) + w.get('dur', 0)
    seen = set()
    for x in evs:
        if x.get('ph') != 'X' or x.get('tid') == 39064:
            continue
        xs, xe = x.get('ts', 0), x.get('ts', 0) + x.get('dur', 0)
        if xs < e_ and xe > s:
            seen.add((tname(x.get('tid')), (x.get('name') or '')[:44]))
    for k in seen:
        overlap[k] += 1
print('OUR work overlapping title waits (of first 40):')
for (t, n), c in overlap.most_common(18):
    print('  %d x %s :: %s' % (c, t, n))
