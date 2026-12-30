"""Where one process's threads wait and burn time, from an `xperf -a dumper -symbols` text:
- contended locks: stacks (samples + context switches) with a lock_contended / WaitOnAddress /
  RtlpWaitOnCriticalSection / SRW wait frame, grouped by the first 3 frames of the process's
  own code above the wait;
- exception handling and VirtualQuery share of the process's CPU samples;
- context switches out per second, per thread, the busiest 15.
usage: py -I xperf_contention.py <dump> <process.exe> [seconds=5]"""
import sys, collections
path, proc = sys.argv[1], sys.argv[2].lower()
secs = float(sys.argv[3]) if len(sys.argv) > 3 else 5.0
own = proc.split('.')[0]
WAITS = ('lock_contended', 'RtlpWaitOnCriticalSection', 'RtlAcquireSRWLock', 'RtlpWaitOnAddress', 'WaitOnAddress')
KEYS = {'exception dispatch': 'KiUserExceptionDispatch', 'VirtualQuery': 'NtQueryVirtualMemory',
        'QueryPerformanceCounter': 'RtlQueryPerformanceCounter'}

chains = collections.Counter()
lock_events = 0
samples = 0
share = collections.Counter()
switches = collections.Counter()
cpu = collections.Counter()
pend = None
kind = None
stack = []


def flush():
    global lock_events
    if not stack:
        return
    if kind == 'S':
        seen = set()
        for f in stack:
            for k, v in KEYS.items():
                if v in f and k not in seen:
                    seen.add(k)
                    share[k] += 1
    idx = [i for i, f in enumerate(stack) if any(w in f for w in WAITS)]
    if idx:
        lock_events += 1
        up = [f.split('!', 1)[1] for f in stack[max(idx) + 1:] if f.startswith(own) and '!' in f][:3]
        chains[' <- '.join(x[:70] for x in up) or '(no frames of ours)'] += 1


with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if s.startswith('SampledProfile,') or s.startswith('CSwitch,'):
            flush()
            stack = []
            pend = None
            p = [x.strip() for x in s.split(',')]
            if s.startswith('SampledProfile,'):
                if len(p) > 7 and p[1].isdigit() and proc + ' (' in p[2].lower():
                    pend, kind = (p[1], p[3]), 'S'
                    samples += 1
                    cpu[int(p[3])] += 1
            elif len(p) > 9 and p[1].isdigit():
                if proc + ' (' in p[8].lower() and p[9].isdigit():
                    switches[int(p[9])] += 1
                if proc + ' (' in p[2].lower():
                    pend, kind = (p[1], p[3]), 'C'
        elif s.startswith('Stack,') and pend:
            p = [x.strip() for x in s.split(',', 5)]
            if len(p) == 6 and (p[1], p[2]) == pend:
                stack.append(p[5])
        elif not s.startswith('Stack,'):
            flush()
            stack = []
            pend = None
    flush()

print(f'{proc}: {samples} CPU samples = {samples / secs / 1000:.2f} cores busy')
print(f'stacks waiting on a lock (samples + switches): {lock_events} ({lock_events / secs:.0f} a second)')
for c, n in chains.most_common(8):
    print(f'  {n:7}  {c}')
for k in KEYS:
    print(f'{k:24} {share[k]:6} samples = {share[k] / secs / 1000:.2f} cores ({100 * share[k] / max(samples, 1):.1f}% of the process)')
print(f'switches out: {sum(switches.values()) / secs:.0f} a second in all; busiest threads:')
for tid, n in switches.most_common(15):
    print(f'  tid {tid:6}  {n / secs:6.0f}/s  cpu {cpu[tid] / secs / 10:4.0f}%')
