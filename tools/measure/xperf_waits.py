"""Where one process's threads wait, by time: CSwitch events whose new thread is in the process,
the stack of the thread switched in (where its wait returns), grouped by the first frames above the
kernel/ntdll wait, summed by WaitTime. usage: py -I xperf_waits.py <dump> <proc.exe> [secs] [top]"""
import sys, collections
path, proc = sys.argv[1], sys.argv[2].lower()
secs = float(sys.argv[3]) if len(sys.argv) > 3 else 5.0
top = int(sys.argv[4]) if len(sys.argv) > 4 else 25
SYS = ('ntoskrnl', 'ntdll', 'KernelBase', 'kernel32', 'hal.dll', 'win32u', 'dxgkrnl', 'dxgmms2', 'win32k')
wait = collections.Counter(); count = collections.Counter(); per_tid = collections.Counter()
pend = None; stack = []; w = 0; tid = 0
def flush():
    if pend and stack:
        frames = [f for f in stack if not any(f.startswith(s) for s in SYS)]
        key = ' <- '.join(f[:60] for f in frames[:3]) or '(system only)'
        wait[key] += w; count[key] += 1; per_tid[tid] += w
with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if s.startswith('CSwitch,'):
            flush(); stack = []; pend = None
            p = [x.strip() for x in s.split(',')]
            if len(p) > 9 and p[1].isdigit() and proc + ' (' in p[2].lower():
                pend = (p[1], p[3]); tid = int(p[3]); w = int(p[6]) if p[6].isdigit() else 0
        elif s.startswith('Stack,'):
            if pend:
                p = [x.strip() for x in s.split(',', 5)]
                if len(p) == 6 and (p[1], p[2]) == pend: stack.append(p[5])
        else:
            flush(); stack = []; pend = None
    flush()
tot = sum(wait.values())
print(f'{proc}: waits {sum(count.values())}, wait time {tot/1e6:.1f} thread-s over {secs} s')
for k, v in wait.most_common(top):
    print(f'{v/1e6/secs*100:7.1f}% of a thread  n={count[k]:6}  {k}')
