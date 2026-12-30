"""One process's CPU samples from an `xperf -a dumper -symbols` text: for each function named
(substring of Image!Function), its inclusive samples and its callers (three frames up).
Also, with no names, the top self and inclusive functions of the process.
usage: py -I xperf_callers.py <dump> <proc.exe> <secs> [name ...]"""
import sys, collections
path, proc, secs = sys.argv[1], sys.argv[2].lower(), float(sys.argv[3])
names = sys.argv[4:]
incl = collections.Counter(); selfc = collections.Counter()
kids = {n: collections.Counter() for n in names}; ninc = collections.Counter()
cur = None; stack = []; total = 0
def flush():
    global total
    if not cur or not stack: return
    total += 1
    selfc[stack[0]] += 1
    for f in set(stack): incl[f] += 1
    for n in names:
        idx = [i for i, f in enumerate(stack) if n in f]
        if not idx: continue
        i = min(idx)  # innermost occurrence
        ninc[n] += 1
        kids[n][" <- ".join(stack[i + 1:i + 4]) or "(top)"] += 1
with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if s.startswith('SampledProfile,'):
            flush(); stack = []
            p = [x.strip() for x in s.split(',')]
            cur = (p[1], p[3]) if len(p) > 3 and proc + ' (' in p[2].lower() else None
        elif s.startswith('Stack,'):
            if cur:
                p = [x.strip() for x in s.split(',', 5)]
                if len(p) == 6 and (p[1], p[2]) == cur: stack.append(p[5])
        elif not s.startswith('Stack,') and cur:
            flush(); cur = None; stack = []
    flush()
c = lambda n: f'{n / secs / 10:6.1f}%c'
print(f'{proc}: {total} samples = {total / secs / 1000:.2f} cores ("%c" = % of one core)')
if not names:
    print('top self:')
    for f, n in selfc.most_common(40): print(f'  {c(n)}  {f[:150]}')
    print('top inclusive (own image):')
    own = [(f, n) for f, n in incl.items() if f.lower().startswith(proc.split('.')[0])]
    for f, n in sorted(own, key=lambda x: -x[1])[:50]: print(f'  {c(n)}  {f[:150]}')
for n in names:
    print(f'== {n}: inclusive {c(ninc[n])}')
    for f, k in kids[n].most_common(18): print(f'     {c(k)}  {f[:150]}')
