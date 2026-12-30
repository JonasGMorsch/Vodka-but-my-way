import json
d = json.load(open(r'@WORK@\victory-cache\logs\run173-timeline.txt', encoding='utf-8'))
evs = d['traceEvents'] if isinstance(d, dict) else d
names = {}
for e in evs:
    if e.get('ph') == 'M' and e.get('name') == 'thread_name':
        names[e.get('tid')] = e.get('args', {}).get('name', '?')
def kind(t):
    n = names.get(t, '?')
    if n.startswith('victory-image'):
        return 'TITLE'
    if 'submit' in n or 'behind' in n or 'relay' in n or n.startswith('victory-late'):
        return 'WORKER'
    return None
waits = []   # (s,e) title waits
works = []   # (s,e) worker X spans (busy incl waits? take non-wait names)
for e in evs:
    if e.get('ph') != 'X':
        continue
    k = kind(e.get('tid'))
    n = (e.get('name') or '').lower()
    if k == 'TITLE' and ('wait' in n or 'present' in n):
        waits.append((e.get('ts', 0), e.get('ts', 0) + e.get('dur', 0)))
    elif k == 'WORKER' and 'wait' not in n and 'idle' not in n and 'stand' not in n:
        works.append((e.get('ts', 0), e.get('ts', 0) + e.get('dur', 0)))
def union(iv):
    iv = sorted(iv)
    out = []
    for s, e in iv:
        if out and s <= out[-1][1]:
            out[-1][1] = max(out[-1][1], e)
        else:
            out.append([s, e])
    return out
def total(iv):
    return sum(e - s for s, e in iv)
def intersect(a, b):
    i = j = 0
    t = 0
    while i < len(a) and j < len(b):
        s = max(a[i][0], b[j][0])
        e = min(a[i][1], b[j][1])
        if e > s:
            tallied = e - s
            t += tallied
        if a[i][1] < b[j][1]:
            i += 1
        else:
            j += 1
    return t
wu, wu2 = union(waits), union(works)
tw, wk = total(wu), total(wu2)
ov = intersect(wu, wu2)
print('title WAIT total %.1f ms; worker BUSY total %.1f ms; overlap %.1f ms' % (tw/1000, wk/1000, ov/1000))
print('=> of title-wait time, worker was busy %.0f%% (async draining: GOOD if high)' % (100*ov/tw if tw else 0))
