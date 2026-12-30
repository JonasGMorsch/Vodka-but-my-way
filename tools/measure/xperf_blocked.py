"""For chosen threads: time off CPU (switch out -> next switch in), by the stack where the wait returns
(first non-system frames), and who readied it. usage: py -I xperf_blocked.py <dump> <proc.exe> <tid> [...]"""
import sys, collections
path, proc = sys.argv[1], sys.argv[2].lower(); tids = set(sys.argv[3:])
SYS = ('ntoskrnl', 'ntdll', 'KernelBase', 'kernel32', 'hal.dll', 'win32u', 'dxgkrnl', 'dxgmms2', 'win32k')
out_at = {}; site = collections.defaultdict(collections.Counter); total = collections.Counter(); span = [None, 0]
by = collections.defaultdict(collections.Counter); last_ready = {}
cur = None; stack = []; dur = 0
def flush():
    if cur and stack:
        fr = [f for f in stack if not any(f.startswith(s) for s in SYS)]
        k = ' <- '.join(f[:55] for f in fr[:2]) or ('(system) ' + stack[0][:50])
        site[cur][k] += dur
with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if s.startswith('Stack,'):
            if cur:
                p = [x.strip() for x in s.split(',', 5)]
                if len(p) == 6 and p[2] == cur: stack.append(p[5])
            continue
        flush(); cur = None; stack = []
        if s.startswith('ReadyThread,'):
            p = [x.strip() for x in s.split(',')]
            if p[1].isdigit() and p[5] in tids: last_ready[p[5]] = p[2].split('(')[0].strip() + ':' + p[3]
        elif s.startswith('CSwitch,'):
            p = [x.strip() for x in s.split(',')]
            if not p[1].isdigit(): continue
            t = int(p[1]); span[0] = span[0] or t; span[1] = t
            if p[9] in tids and proc + ' (' in p[8].lower(): out_at[p[9]] = t
            if p[3] in tids and proc + ' (' in p[2].lower() and p[3] in out_at:
                dur = t - out_at.pop(p[3]); cur = p[3]; total[cur] += dur
                by[cur][last_ready.pop(cur, '?')] += dur
    flush()
secs = (span[1] - span[0]) / 1e6
for t in sys.argv[3:]:
    print(f'tid {t}: off CPU {100*total[t]/1e6/secs:.1f}% of {secs:.1f} s')
    for k, v in site[t].most_common(5): print(f'   {100*v/1e6/secs:5.1f}%  {k}')
    print('   readied by (time-weighted):', ', '.join(f'{k} {100*v/1e6/secs:.0f}%' for k, v in by[t].most_common(5)))
