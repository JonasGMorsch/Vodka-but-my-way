"""Wake-up cost of one process's threads: for each wait that ends (CSwitch in with WaitTime), the wait's
length; for each ReadyThread of a thread, the time until it runs (ready -> CSwitch in: scheduling delay),
and the idle state the CPU came from (PrevCState). Per thread group by wake rate.
usage: py -I xperf_wakelat.py <dump> <proc.exe> [secs=5]"""
import sys, collections
path, proc = sys.argv[1], sys.argv[2].lower()
secs = float(sys.argv[3]) if len(sys.argv) > 3 else 5.0
ready_at = {}; delays = collections.defaultdict(list); waits = collections.defaultdict(list)
cstate = collections.Counter(); hdr = None
with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if s.startswith('ReadyThread,'):
            p = [x.strip() for x in s.split(',')]
            if p[1].isdigit() and proc + ' (' in p[4].lower():
                ready_at[int(p[5])] = int(p[1])
        elif s.startswith('CSwitch,'):
            p = [x.strip() for x in s.split(',')]
            if not p[1].isdigit():
                hdr = p; continue
            if proc + ' (' in p[2].lower():
                tid = int(p[3]); t = int(p[1])
                if tid in ready_at:
                    delays[tid].append(t - ready_at.pop(tid))
                    cstate[p[20]] += 1
                if p[7].isdigit(): waits[tid].append(int(p[7]))
def pct(xs, q):
    xs = sorted(xs); return xs[min(len(xs) - 1, int(q * len(xs)))] if xs else 0
print('header WaitTime col:', hdr[7] if hdr else '?', ' PrevCState col:', hdr[20] if hdr else '?')
alld = [d for v in delays.values() for d in v]
print(f'{proc}: {len(alld)} wakes in {secs:g} s ({len(alld)/secs:.0f}/s); ready->running us: median {pct(alld,.5)}, p90 {pct(alld,.9)}, p99 {pct(alld,.99)}; total {sum(alld)/1e6:.2f} thread-s')
print('CPU idle state woken from (PrevCState):', dict(cstate.most_common()))
print('threads by wakes/s: wakes/s, ready->run median/p90 us, waits median/p90 us, time in ready per s (ms)')
for tid, d in sorted(delays.items(), key=lambda kv: -len(kv[1]))[:16]:
    w = waits[tid]
    print(f'  {tid:6d} {len(d)/secs:6.0f}/s  ready {pct(d,.5):5d}/{pct(d,.9):5d}  wait {pct(w,.5):6d}/{pct(w,.9):6d}  in ready {sum(d)/1e3/secs:6.1f} ms/s')
