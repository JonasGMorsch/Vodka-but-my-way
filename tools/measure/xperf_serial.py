"""Where a process runs serially: running intervals per thread from CSwitch (in/out), the time spent at
each count of running threads, and for CPU samples taken while few run (<= low), which threads and
functions those are (the serial part a frame waits on).
usage: py -I xperf_serial.py <dump> <proc.exe> [low=3]"""
import sys, collections, bisect
path, proc = sys.argv[1], sys.argv[2].lower()
low = int(sys.argv[3]) if len(sys.argv) > 3 else 3
events = []  # (t, +1/-1, tid)
running = {}  # cpu -> tid of ours running
samples = []  # (t, tid, frame)
cur = None; stack = []
def flush():
    if cur and stack:
        f = next((f for f in stack if not f.startswith('ntoskrnl') and not f.startswith('ntdll')), stack[0])
        larpf = next((f for f in stack if f.startswith('larp.exe!')), '-')
        samples.append((cur[0], cur[1], f[:80], larpf[:80]))
with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if s.startswith('Stack,'):
            if cur:
                p = [x.strip() for x in s.split(',', 5)]
                if len(p) == 6 and p[2] == str(cur[1]): stack.append(p[5])
            continue
        flush(); cur = None; stack = []
        if s.startswith('CSwitch,'):
            p = [x.strip() for x in s.split(',')]
            if not p[1].isdigit(): continue
            t = int(p[1]); cpu = int(p[16])
            if cpu in running:
                events.append((t, -1, running.pop(cpu)))
            if proc + ' (' in p[2].lower():
                running[cpu] = int(p[3]); events.append((t, 1, int(p[3])))
        elif s.startswith('SampledProfile,'):
            p = [x.strip() for x in s.split(',')]
            if len(p) > 3 and proc + ' (' in p[2].lower() and p[1].isdigit():
                cur = (int(p[1]), int(p[3]))
    flush()
events.sort()
times = []; counts = []; n = 0
at = collections.Counter(); last = events[0][0]
for t, d, _ in events:
    at[n] += t - last; last = t; n = max(0, n + d); times.append(t); counts.append(n)
tot = sum(at.values())
print(f'{proc}: time at each count of running threads (span {tot/1e6:.2f} s):')
acc = 0
for k in sorted(at):
    acc += at[k]
    if at[k] / tot > 0.005: print(f'  {k:3d} running: {100*at[k]/tot:5.1f}%  (cum {100*acc/tot:5.1f}%)')
avg = sum(k * v for k, v in at.items()) / tot
print(f'  mean running {avg:.1f} threads')
th = collections.Counter(); fn = collections.Counter(); lf = collections.Counter(); m = 0
for t, tid, f, l in samples:
    i = bisect.bisect_right(times, t) - 1
    if i >= 0 and counts[i] <= low:
        m += 1; th[tid] += 1; fn[f] += 1; lf[l] += 1
print(f'samples while <= {low} run: {m} of {len(samples)} ({100*m/max(1,len(samples)):.1f}%)')
print(' threads:', ', '.join(f'{t}:{100*v/m:.0f}%' for t, v in th.most_common(10)))
print(' functions (first non-kernel frame):')
for f, v in fn.most_common(15): print(f'   {100*v/m:5.1f}%  {f}')
print(' innermost larp.exe frame:')
for f, v in lf.most_common(12): print(f'   {100*v/m:5.1f}%  {f}')
