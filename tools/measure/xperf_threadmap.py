"""Per thread of one process: CPU (samples), wait time (CSwitch WaitTime of switch-ins), the top self frame,
the top wait site, and which threads ready it most (ReadyThread). Finds the serial chain a frame waits on.
usage: py -I xperf_threadmap.py <dump> <proc.exe> [secs=5] [top=25]"""
import sys, collections
path, proc = sys.argv[1], sys.argv[2].lower()
secs = float(sys.argv[3]) if len(sys.argv) > 3 else 5.0
top = int(sys.argv[4]) if len(sys.argv) > 4 else 25
SYS = ('ntoskrnl', 'ntdll', 'KernelBase', 'kernel32', 'hal.dll', 'win32u', 'dxgkrnl', 'dxgmms2', 'win32k')
cpu = collections.Counter(); selff = collections.defaultdict(collections.Counter)
wt = collections.Counter(); wsite = collections.defaultdict(collections.Counter)
readied = collections.defaultdict(collections.Counter); nready = collections.Counter()
kind = None; key = None; stack = []; w = 0
def flush():
    if kind == 'S' and stack:
        f = next((f for f in stack if not f.startswith('ntoskrnl')), stack[0]); selff[key][f[:70]] += 1
    elif kind == 'C' and stack:
        fr = [f for f in stack if not any(f.startswith(s) for s in SYS)]
        wsite[key][(fr[0][:70] if fr else '(system)')] += w
with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if s.startswith('Stack,'):
            if kind:
                p = [x.strip() for x in s.split(',', 5)]
                if len(p) == 6 and p[2] == str(key): stack.append(p[5])
            continue
        flush(); kind = None; stack = []
        if s.startswith('SampledProfile,'):
            p = [x.strip() for x in s.split(',')]
            if len(p) > 3 and proc + ' (' in p[2].lower() and p[3].isdigit():
                key = int(p[3]); cpu[key] += 1; kind = 'S'
        elif s.startswith('CSwitch,'):
            p = [x.strip() for x in s.split(',')]
            if len(p) > 9 and p[1].isdigit() and proc + ' (' in p[2].lower():
                key = int(p[3]); w = int(p[7]) if p[7].isdigit() else 0; wt[key] += w; kind = 'C'
        elif s.startswith('ReadyThread,'):
            p = [x.strip() for x in s.split(',')]
            if len(p) > 5 and p[1].isdigit() and proc + ' (' in p[4].lower():
                r = int(p[5]); src = int(p[3]) if proc + ' (' in p[2].lower() else p[2].split('(')[0].strip()
                readied[r][src] += 1; nready[r] += 1
    flush()
print(f'{proc}: threads by CPU over {secs:g} s (cpu% of a core, wait% of the time, wakes/s)')
for t, n in cpu.most_common(top):
    sf = selff[t].most_common(1); ws = wsite[t].most_common(2)
    rd = ', '.join(f'{k}:{v}' for k, v in readied[t].most_common(4))
    print(f'{t:6d} cpu {n/secs/10:5.1f}%  wait {wt[t]/1e4/secs:5.1f}%  wakes {nready[t]/secs:6.0f}/s  self {sf[0][0] if sf else "-"}')
    for site, v in ws: print(f'          waits {v/1e4/secs:5.1f}% at {site}')
    print(f'          woken by {rd}')
