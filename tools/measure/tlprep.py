"""Preparing profile from a VICTORY_TIMELINE recording (Chrome trace json).
Usage: py -I tlprep.py <file.json> [thread-substring=victory-submit] [top=30]
Per thread: busy time per frame; for the chosen thread: SELF time (span minus nested spans on the
same thread) by span name, per frame, and inclusive time of the top-level spans."""
import json
import sys
from collections import defaultdict

path = sys.argv[1]
want = sys.argv[2] if len(sys.argv) > 2 else 'victory-submit'
top = int(sys.argv[3]) if len(sys.argv) > 3 else 30
d = json.load(open(path, encoding='utf-8'))
evs = d['traceEvents'] if isinstance(d, dict) else d
names = {}
for e in evs:
    if e.get('ph') == 'M' and e.get('name') == 'thread_name':
        names[e.get('tid')] = e.get('args', {}).get('name', '?')
xs = [e for e in evs if e.get('ph') == 'X' and 'dur' in e]
if not xs:
    sys.exit('no spans')
t0 = min(e['ts'] for e in xs)
t1 = max(e['ts'] + e['dur'] for e in xs)
# frames: count of present-ish markers, else window length / median frame
presents = [e for e in evs if 'present' in (e.get('name') or '').lower() and e.get('ph') in ('X', 'i', 'I')]
span_ms = (t1 - t0) / 1000.0
print(f'{path}: {len(xs)} spans over {span_ms:.1f} ms; present-named events: {len(presents)}')
by_tid = defaultdict(list)
for e in xs:
    by_tid[e['tid']].append(e)


def busy(spans):
    # union of top-level intervals
    iv = sorted((e['ts'], e['ts'] + e['dur']) for e in spans)
    tot, cur = 0, None
    for a, b in iv:
        if cur is None or a > cur[1]:
            if cur:
                tot += cur[1] - cur[0]
            cur = [a, b]
        else:
            cur[1] = max(cur[1], b)
    if cur:
        tot += cur[1] - cur[0]
    return tot


frames = None
# frames from the lane's "present" spans if any, else 8 per window guess
lane = [t for t in by_tid if want in (names.get(t) or '')]
print('threads (busy ms over the window, top 15):')
for t, sp in sorted(by_tid.items(), key=lambda kv: -busy(kv[1]))[:15]:
    print(f'  {busy(sp)/1000:8.1f}  {len(sp):6d} spans  {names.get(t, t)}')
if not lane:
    sys.exit(f'no thread named like {want}')
for t in lane:
    sp = sorted(by_tid[t], key=lambda e: (e['ts'], -e['dur']))
    self_t = defaultdict(float)
    count = defaultdict(int)
    incl_top = defaultdict(float)
    stack = []  # (end, name, child_time_index)
    child = []
    for e in sp:
        a, b = e['ts'], e['ts'] + e['dur']
        while stack and stack[-1][0] <= a:
            stack.pop()
        if stack:
            child[stack[-1][2]] += min(b, stack[-1][0]) - a
        else:
            incl_top[e['name']] += e['dur']
        child.append(0.0)
        stack.append((b, e['name'], len(child) - 1))
        e['_ci'] = len(child) - 1
    for e in sp:
        s = e['dur'] - child[e['_ci']]
        self_t[e['name']] += s
        count[e['name']] += 1
    b = busy(sp)
    nf = sum(1 for e in sp if e['name'] == 'the line: a present') or 1
    print(f'\nframes (lane presents): {nf}; per-frame busy {b/1000/nf:.1f} ms')
    print(f'thread {names.get(t, t)}: busy {b/1000:.1f} ms of {span_ms:.1f} ms window')
    print(' SELF time by span (ms over window, % of busy, count):')
    for n, v in sorted(self_t.items(), key=lambda kv: -kv[1])[:top]:
        print(f'  {v/1000:8.2f} {v/1000/nf:6.2f}/fr {100*v/b:5.1f}%  x{count[n]:<5d} {n[:110]}')
    print(' TOP-LEVEL inclusive:')
    for n, v in sorted(incl_top.items(), key=lambda kv: -kv[1])[:12]:
        print(f'  {v/1000:8.2f} {100*v/b:5.1f}%  {n[:110]}')
