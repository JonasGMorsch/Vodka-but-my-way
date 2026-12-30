import json
from collections import defaultdict
p = r'@WORK@\victory-cache\logs\run173-timeline.txt'
d = json.load(open(p, encoding='utf-8'))
evs = d['traceEvents'] if isinstance(d, dict) else d
names = {}
for e in evs:
    if e.get('ph') == 'M' and e.get('name') == 'thread_name':
        names[e.get('tid')] = e.get('args', {}).get('name', '?')
def kind(tid):
    n = names.get(tid, '?')
    if n.startswith('victory-image'):
        return 'TITLE'
    if 'submit' in n or 'behind' in n or 'relay' in n or n.startswith('victory-late'):
        return 'WORKER'
    if 'records' in n:
        return 'RECORD'
    if 'list-' in n:
        return 'LIST'
    if 'wide' in n:
        return 'WIDE'
    if 'aside' in n or 'views' in n:
        return 'ASIDE/VIEWS'
    return None
# group X spans per thread
per_thread = defaultdict(list)
for e in evs:
    if e.get('ph') != 'X':
        continue
    k = kind(e.get('tid'))
    if k not in ('TITLE','WORKER'):
        continue
    per_thread[(k, e.get('tid'))].append((e.get('ts',0), e.get('dur',0), (e.get('name') or '')[:80]))
print('threads:', {k: len(v) for (k,t), v in per_thread.items()})
def exclusive(spans):
    # spans: list of (s,dur,name). compute exclusive by sweep: standard nested interval subtraction
    # sort by start, longest first for same start
    spans = sorted(spans, key=lambda x: (x[0], -(x[1])))
    # build stack-based exclusive using events
    ev = []
    for s,dur,n in spans:
        if dur <= 0:
            continue
        ev.append((s, 1, n, dur))       # enter
        ev.append((s+dur, -1, n, dur))  # exit
    ev.sort(key=lambda x: (x[0], x[1]))
    from collections import Counter
    stack = []
    last_t = None
    exc = Counter()
    tot = Counter()
    for t, typ, n, dur in ev:
        if last_t is not None and stack and t > last_t:
            exc[stack[-1]] += (t - last_t)
        if typ == 1:
            stack.append(n)
            tot[n] += dur
        else:
            # pop most recent matching
            if n in stack:
                # remove last occurrence
                for i in range(len(stack)-1, -1, -1):
                    if stack[i] == n:
                        del stack[i]
                        break
        last_t = t
    return exc, tot
for key in sorted(per_thread):
    k, tid = key
    if k != 'WORKER':
        continue
    exc, tot = exclusive(per_thread[key])
    print('== WORKER tid', tid, names.get(tid,'?'), 'spans', len(per_thread[key]))
    for n, us in exc.most_common(15):
        print('   excl %8.1f ms  incl-total %8.1f ms  %s' % (us/1000, tot[n]/1000, n[:90]))
    break
# also title waits total for scale
for key in sorted(per_thread):
    k, tid = key
    if k != 'TITLE':
        continue
    exc, tot = exclusive(per_thread[key])
    print('== TITLE tid', tid, 'top exclusive:')
    for n, us in exc.most_common(12):
        print('   excl %8.1f ms  %s' % (us/1000, n[:90]))
    break
print('done')
