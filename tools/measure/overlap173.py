import json
from collections import defaultdict
d = json.load(open(r'@WORK@\victory-cache\logs\run173-timeline.txt', encoding='utf-8'))
evs = d['traceEvents'] if isinstance(d, dict) else d
names = {}
for e in evs:
    if e.get('ph') == 'M' and e.get('name') == 'thread_name':
        names[e.get('tid')] = e.get('args', {}).get('name', '?')
def tname(t):
    n = names.get(t, '?')
    return 'TITLE' if n.startswith('victory-image') else n[:40]
# collect X spans per (thread-kind)
spans = defaultdict(list)
for e in evs:
    if e.get('ph') != 'X':
        continue
    k = tname(e.get('tid'))
    if k == 'TITLE':
        k = 'TITLE'
    elif 'submit' in k or 'behind' in k or 'relay' in k or 'late' in k:
        k = 'SUBMIT-WORKER'
    spans[k].append((e.get('ts', 0), e.get('ts', 0) + e.get('dur', 0)))
print('groups:', {k: len(v) for k, v in spans.items()})
def busy(v):
    v = sorted(v)
    tot = 0
    cur_s, cur_e = -1, -1
    for s, e in v:
        if s > cur_e:
            tot += max(0, cur_e - cur_s)
            cur_s, cur_e = s, e
        else:
            cur_e = max(cur_e, e)
    tot += max(0, cur_e - cur_s)
    return tot, (v[-1][1] - v[0][0]) if v else 1
for k in ['TITLE', 'SUBMIT-WORKER']:
    b, span = busy(spans[k])
    print('%s busy %.1fs of %.1fs window (%.0f%%)' % (k, b/1e6, span/1e6, 100*b/span if span else 0))
# overlap: fraction of submit-worker busy time concurrent with TITLE busy
sub = sorted(spans['SUBMIT-WORKER'])
ttl = sorted(spans['TITLE'])
def overlap(a, b):
    i = j = 0
    ov = 0
    cur = None
    # merge b into intervals
    bi = []
    for s, e in b:
        if bi and s <= bi[-1][1]:
            bi[-1][1] = max(bi[-1][1], e)
        else:
            bi.append([s, e])
    for s, e in a:
        while bi and bi[0][1] <= s:
            bi.pop(0)
        for bs, be in bi:
            if bs >= e:
                break
            ov += max(0, min(e, be) - max(s, bs))
    return ov
sub_busy, _ = busy(spans['SUBMIT-WORKER'])
ov = overlap(sub, ttl)
print('submit-worker busy %.1fs, of which overlapped with TITLE busy: %.1fs (%.0f%% truly async)' % (sub_busy/1e6, ov/1e6, 100*ov/sub_busy if sub_busy else 0))
