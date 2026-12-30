"""What the title's threads wait on, from an xperf dumper text (-symbols -stacktimeshifting,
CSWITCH + READYTHREAD with stacks). Streaming (one pass, events not kept): fit for 10 GB dumps.

Usage: py titlewait.py tprofNNN.dump.txt runNNN.threads.csv PID [group] [out.txt]
group: TITLE (default: unnamed threads = the title's) or a thread name / victory group.

Per thread of the group: on-CPU, off-CPU. For the busiest threads (by on-CPU): off-CPU by where
they blocked (first frame in victory.exe or, failing that, the title's or the system's leaf frame)
and by who woke them (the waking thread's group and its first victory frame).
"""
import sys, csv, collections, re

dump, tcsv, pid = sys.argv[1], sys.argv[2], sys.argv[3]
want = sys.argv[4] if len(sys.argv) > 4 else 'TITLE'
only = set(sys.argv[sys.argv.index('--tids') + 1].split(',')) if '--tids' in sys.argv else None
out = open(sys.argv[5], 'w', encoding='utf-8') if len(sys.argv) > 5 and not sys.argv[5].startswith('--') else sys.stdout
names = {}
for r in csv.DictReader(open(tcsv)):
    if r['tid'] != '0':
        names[r['tid']] = r['name']


def group(tid):
    if only is not None and tid in only:
        return want
    n = names.get(tid, '?')
    if n == '-':
        return 'TITLE' if only is None else 'TITLE_OTHER'
    return re.sub(r'[-_]?\d+$', '', n) if n.startswith('victory') else n


pidtag = '(%s)' % pid


def own(frames):
    """First victory frame from the leaf (preferring a victory_* crate), else the first non-system frame."""
    first = None
    for f in frames:
        if f.startswith('victory.exe!'):
            fn = f[len('victory.exe!'):]
            if first is None:
                first = fn
            if fn.startswith('victory'):
                return fn if first.startswith('victory') else first.split('<')[0] + ' <- ' + fn
    if first:
        return first
    for f in frames:
        if not f.startswith(('ntoskrnl.exe', 'ntkrnlmp.exe', 'ntdll.dll', 'KernelBase.dll', 'kernel32.dll', '?')):
            return f
    return frames[0] if frames else '-'


def short(fn, n=130):
    fn = re.sub(r'<[^<>]*(<[^<>]*>[^<>]*)*>', '<..>', fn or '-')
    return fn[:n]


on_t = collections.Counter()      # tid -> us on CPU
off_t = collections.Counter()     # tid -> us off CPU
in_at = {}                        # tid -> ts switched in
off_at = {}                       # tid -> (ts, frame, reason)
last_waker = {}                   # tid -> (group, frame)
block = collections.defaultdict(collections.Counter)   # tid -> (frame, reason) -> us
block_n = collections.defaultdict(collections.Counter)
waker = collections.defaultdict(collections.Counter)   # tid -> (group, frame) -> us
t0 = t1 = None


def mine(tid, proc):
    return pidtag in proc and group(tid) == want or (want not in ('TITLE',) and names.get(tid) == want and pidtag in proc)


def handle(ev):
    global t0, t1
    kind, ts, d, st = ev
    t0 = ts if t0 is None else t0
    t1 = ts
    if kind == 'rd':
        if group(d['rdy']) == want or names.get(d['rdy']) == want:
            fr = [f for t, f in st if t == d['waker']] or [f for _, f in st]
            last_waker[d['rdy']] = (group(d['waker']), short(own(fr), 100))
        return
    old, new = d['old'], d['new']
    if pidtag in d['old_proc'] and (group(old) == want or names.get(old) == want):
        fr = [f for t, f in st if t == old] or [f for _, f in st]
        off_at[old] = (ts, short(own(fr)), d['reason'])
        if old in in_at:
            on_t[old] += ts - in_at.pop(old)
    if pidtag in d['new_proc'] and (group(new) == want or names.get(new) == want):
        in_at[new] = ts
        if new in off_at:
            t, blk, why = off_at.pop(new)
            dt = ts - t
            off_t[new] += dt
            w = last_waker.pop(new, ('(preempted/none)', '-'))
            block[new][(blk, why)] += dt
            block_n[new][(blk, why)] += 1
            waker[new][w] += dt


cur = None
stack = []
for line in open(dump, encoding='utf-8', errors='replace'):
    if line.startswith('            Stack,') or line.lstrip().startswith('Stack,'):
        if cur is not None:
            p = [x.strip() for x in line.split(',', 5)]
            if len(p) >= 6:
                stack.append((p[2], p[5]))
        continue
    s = line.lstrip()
    if s.startswith('CSwitch,') and pidtag in s:
        if cur is not None:
            handle((cur[0], cur[1], cur[2], stack))
        p = [x.strip() for x in s.split(',')]
        try:
            ts = int(p[1])
        except ValueError:
            cur, stack = None, []
            continue
        cur, stack = ('cs', ts, dict(new=p[3], new_proc=p[2], old=p[9], old_proc=p[8], state=p[12], reason=p[13])), []
        continue
    if s.startswith('ReadyThread,') and pidtag in s:
        if cur is not None:
            handle((cur[0], cur[1], cur[2], stack))
        p = [x.strip() for x in s.split(',')]
        try:
            ts = int(p[1])
        except ValueError:
            cur, stack = None, []
            continue
        cur, stack = ('rd', ts, dict(waker=p[3], rdy=p[5])), []
        continue
    if cur is not None and s.strip():
        handle((cur[0], cur[1], cur[2], stack))
        cur, stack = None, []
if cur is not None:
    handle((cur[0], cur[1], cur[2], stack))

span = ((t1 or 0) - (t0 or 0)) or 1
tids = sorted(set(on_t) | set(off_t), key=lambda t: -on_t[t])
print(f'group {want}: {len(tids)} threads, window {span/1e6:.2f} s, on-CPU total {sum(on_t.values())/1e3:.0f} ms', file=out)
print('\n== threads by on-CPU (ms on, ms off, % busy)', file=out)
for t in tids[:25]:
    print(f'  tid {t:>6}  on {on_t[t]/1e3:8.0f}  off {off_t[t]/1e3:8.0f}  {100*on_t[t]/span:5.1f}%', file=out)
for t in tids[:8]:
    offsum = sum(block[t].values()) or 1
    print(f'\n######## tid {t}: on {on_t[t]/1e3:.0f} ms ({100*on_t[t]/span:.1f}%), off {offsum/1e3:.0f} ms', file=out)
    print('  -- off-CPU by where it blocked (ms, %, count)', file=out)
    for (blk, why), v in block[t].most_common(12):
        print(f'    {v/1e3:8.0f} {100*v/offsum:5.1f}% {block_n[t][(blk, why)]:6d}  [{why}] {blk}', file=out)
    print('  -- off-CPU by who woke it (ms, %)', file=out)
    for (g, f), v in waker[t].most_common(10):
        print(f'    {v/1e3:8.0f} {100*v/offsum:5.1f}%  {g}: {f}', file=out)
# All the group's threads together, by where they blocked and who woke them.
allb = collections.Counter(); allw = collections.Counter()
for t in tids:
    allb.update(block[t]); allw.update(waker[t])
tot = sum(allb.values()) or 1
print(f'\n######## ALL {want} threads: off {tot/1e3:.0f} ms', file=out)
for (blk, why), v in allb.most_common(25):
    print(f'    {v/1e3:8.0f} {100*v/tot:5.1f}%  [{why}] {blk}', file=out)
print('  -- by who woke them', file=out)
for (g, f), v in allw.most_common(20):
    print(f'    {v/1e3:8.0f} {100*v/tot:5.1f}%  {g}: {f}', file=out)
