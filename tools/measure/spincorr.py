"""Which thread events come right before a spinning thread stops spinning (xperf dumper text). Streaming.

py spincorr.py DUMP THREADS_CSV PID SPIN_TID SPIN_FRAME [--win MS] [--out FILE]

A spin run = consecutive SampledProfile samples of SPIN_TID with SPIN_FRAME on the stack; it ends at
the first sample without it. Every switch-out of another thread of PID is keyed by (thread group, first
victory frame where it blocked); for each key: share of spin ends with such an event in the WIN ms
before, against the same share at random moments inside spin runs (the baseline). Lift >> 1 = the
spin very likely waits for that event.
"""
import sys, csv, re, bisect, random, collections

a = [x for x in sys.argv[1:]]
dump, tcsv, pid, spin_tid, spin_frame = a[:5]
win = float(a[a.index('--win') + 1]) if '--win' in a else 2.0
out = open(a[a.index('--out') + 1], 'w', encoding='utf-8') if '--out' in a else sys.stdout
pidtag = '(%s)' % pid
names = {r['tid']: r['name'] for r in csv.DictReader(open(tcsv)) if r['tid'] != '0'}


def group(tid):
    n = names.get(tid, '?')
    if n == '-':
        return 'TITLE'
    return re.sub(r'[-_]?\d+$', '', n) if n.startswith(('victory', 'dstorage')) else n


def own(frames):
    for f in frames:
        if f.startswith('victory.exe!'):
            return re.sub(r'<[^<>]*(<[^<>]*>[^<>]*)*>', '<..>', f[12:])[:90]
    for f in frames:
        if 'victory-image' in f:
            return f.split('!')[-1]
    return frames[0][:60] if frames else '-'


events = collections.defaultdict(list)   # key -> [ts us]
spin_runs = []                            # (start, end)
run_start = None
last_spin_ts = None
cur = None
stack = []


def flush():
    global run_start, last_spin_ts
    if cur is None:
        return
    kind, ts, info = cur
    if kind == 'sp':
        spinning = any(spin_frame in f for f in stack)
        if spinning:
            if run_start is None:
                run_start = ts
            last_spin_ts = ts
        elif run_start is not None:
            spin_runs.append((run_start, ts))
            run_start = None
    else:
        old = info
        fr = [f for t, f in stack if t == old] or [f for _, f in stack]
        events[(group(old), own(fr))].append(ts)


for line in open(dump, encoding='utf-8', errors='replace'):
    s = line.lstrip()
    if s.startswith('Stack,'):
        if cur is not None:
            p = [x.strip() for x in s.split(',', 5)]
            if len(p) >= 6:
                stack.append((p[2], p[5]) if cur[0] == 'cs' else p[5])
        continue
    if cur is not None:
        if cur[0] == 'sp':
            stack = [f if isinstance(f, str) else f[1] for f in stack]
        flush()
        cur, stack = None, []
    if pidtag not in s:
        continue
    if s.startswith('SampledProfile,'):
        p = [x.strip() for x in s.split(',')]
        if len(p) > 3 and p[3] == spin_tid:
            try:
                cur = ('sp', int(p[1]), None)
            except ValueError:
                pass
    elif s.startswith('CSwitch,'):
        p = [x.strip() for x in s.split(',')]
        try:
            ts = int(p[1])
        except ValueError:
            continue
        if pidtag in p[8] and p[9] != spin_tid:
            cur = ('cs', ts, p[9])
if cur is not None:
    flush()

ends = [e for _, e in spin_runs]
random.seed(1)
base = []
for s0, e0 in spin_runs:
    if e0 - s0 > 2000:
        base.append(random.uniform(s0 + 1000, e0 - 1000))
W = win * 1000


def share(ts_list, times):
    if not times:
        return 0.0
    hit = 0
    for t in times:
        i = bisect.bisect_right(ts_list, t)
        if i and t - ts_list[i - 1] <= W:
            hit += 1
    return hit / len(times)


rows = []
for k, v in events.items():
    if len(v) < 50:
        continue
    v.sort()
    se, sb = share(v, ends), share(v, base)
    rows.append(((se + 0.01) / (sb + 0.01), se, sb, len(v), k))
rows.sort(key=lambda r: -r[0])
print(f'{len(spin_runs)} spin runs, {len(base)} baseline points, window {win} ms before', file=out)
print('lift   at-end  baseline  events  group | where it blocked', file=out)
for lift, se, sb, n, (g, f) in rows[:45]:
    print(f'{lift:5.2f}  {100*se:5.1f}%  {100*sb:5.1f}%  {n:7d}  {g} | {f}', file=out)
