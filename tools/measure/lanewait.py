"""Where one thread (default victory-submit) spends its off-CPU time, from an xperf dumper text
(-symbols -stacktimeshifting, CSWITCH+READYTHREAD with stacks).
Usage: py lanewait.py profNNN.dump.txt runNNN.threads.csv PID [thread-name] [out.txt]
For each switch-out of the thread: the blocking frame (first victory frame of the CSwitch stack, whose
ThreadID is the thread switched out), off-CPU time until its next switch-in, and the waker (ReadyThread
naming it as Rdy TID: the readying thread's group and its first victory frame).
Also: on-CPU time, so the busy % of the window is known."""
import sys, csv, collections, re

dump, tcsv, pid = sys.argv[1], sys.argv[2], sys.argv[3]
want = sys.argv[4] if len(sys.argv) > 4 else 'victory-submit'
out = open(sys.argv[5], 'w', encoding='utf-8') if len(sys.argv) > 5 else sys.stdout
names = {}
for r in csv.DictReader(open(tcsv)):
    if r['tid'] != '0':
        names[r['tid']] = r['name']
def group(tid):
    n = names.get(tid, '?')
    if n == '-':
        return 'TITLE'
    return re.sub(r'[-_]?\d+$', '', n) if n.startswith('victory') else n
tids = {t for t, n in names.items() if n == want}
pidtag = '(%s)' % pid

def own(frames):
    first = None
    for f in frames:
        if f.startswith('victory.exe!'):
            fn = f[len('victory.exe!'):]
            if first is None:
                first = fn
            if fn.startswith('victory'):
                return fn if first.startswith('victory') else first.split('<')[0] + ' <- ' + fn
    return first or (frames[0] if frames else '-')
def short(fn, n=120):
    fn = re.sub(r'<[^<>]*(<[^<>]*>[^<>]*)*>', '<..>', fn or '-')
    return fn[:n]

# Pass 1: events in order; stacks keyed by (timestamp, threadid) of the event they follow.
events = []  # (kind, ts, data)
cur = None
stack = []
def flush():
    global cur, stack
    if cur is not None:
        events.append((cur[0], cur[1], cur[2], stack))
    cur, stack = None, []
for line in open(dump, encoding='utf-8', errors='replace'):
    s = line.strip()
    if s.startswith('Stack,'):
        p = [x.strip() for x in s.split(',', 5)]
        if cur is not None and len(p) >= 6 and p[1] == str(cur[1]):
            stack.append((p[2], p[5]))
        continue
    if s.startswith('CSwitch,') and pidtag in s:
        flush()
        p = [x.strip() for x in s.split(',')]
        try:
            ts = int(p[1])
        except ValueError:
            continue
        # New proc, New TID, ..., Old proc, Old TID, ..., OldState, Wait Reason
        cur = ('cs', ts, dict(new=p[3], new_proc=p[2], old=p[9], old_proc=p[8], state=p[12], reason=p[13]))
        continue
    if s.startswith('ReadyThread,') and pidtag in s:
        flush()
        p = [x.strip() for x in s.split(',')]
        try:
            ts = int(p[1])
        except ValueError:
            continue
        cur = ('rd', ts, dict(waker=p[3], rdy=p[5]))
        continue
    if cur is not None and s and not s.startswith('Stack,'):
        flush()
flush()

off_at = {}      # tid -> (ts, block frame, reason)
last_waker = {}  # tid -> (group, frame)
block_t = collections.Counter(); block_n = collections.Counter()
waker_t = collections.Counter()
pair_t = collections.Counter()
on_t = 0; in_at = {}
t0 = events[0][1] if events else 0; t1 = events[-1][1] if events else 0
for kind, ts, d, st in events:
    if kind == 'rd':
        if d['rdy'] in tids:
            fr = [f for t, f in st if t == d['waker']] or [f for _, f in st]
            last_waker[d['rdy']] = (group(d['waker']), short(own(fr), 80))
        continue
    old, new = d['old'], d['new']
    if old in tids and pidtag in d['old_proc']:
        fr = [f for t, f in st if t == old] or [f for _, f in st]
        off_at[old] = (ts, short(own(fr)), d['reason'])
        if old in in_at:
            on_t += ts - in_at.pop(old)
    if new in tids and pidtag in d['new_proc']:
        in_at[new] = ts
        if new in off_at:
            t, blk, why = off_at.pop(new)
            dt = ts - t
            w = last_waker.pop(new, ('(preempted/none)', '-'))
            block_t[(blk, why)] += dt; block_n[(blk, why)] += 1
            waker_t[w] += dt
            pair_t[(blk, w[0])] += dt

span = (t1 - t0) or 1
offsum = sum(block_t.values())
print(f'thread {want} tids {sorted(tids)}: window {span/1e6:.2f} s, on-CPU {on_t/1e3:.0f} ms ({100*on_t/span:.1f}%), off-CPU {offsum/1e3:.0f} ms ({100*offsum/span:.1f}%)', file=out)
print('\n== off-CPU by where it blocked (ms, % of off, count)', file=out)
for (blk, why), t in block_t.most_common(25):
    print(f'  {t/1e3:8.0f} {100*t/max(offsum,1):5.1f}% {block_n[(blk,why)]:6d}  [{why}] {blk}', file=out)
print('\n== off-CPU by who woke it (ms)', file=out)
for (g, f), t in waker_t.most_common(20):
    print(f'  {t/1e3:8.0f} {100*t/max(offsum,1):5.1f}%  {g}: {f}', file=out)
print('\n== block x waker group (ms)', file=out)
for (blk, g), t in pair_t.most_common(20):
    print(f'  {t/1e3:8.0f}  {g:22s} {blk}', file=out)
