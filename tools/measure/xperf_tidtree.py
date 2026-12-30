"""One thread's CPU samples: top self frames and top inclusive larp.exe functions, and callers
(three frames up) of the top self frames. usage: py -I xperf_tidtree.py <dump> <tid> [secs=5] [top=20]"""
import sys, collections
path, tid = sys.argv[1], sys.argv[2]
secs = float(sys.argv[3]) if len(sys.argv) > 3 else 5.0
top = int(sys.argv[4]) if len(sys.argv) > 4 else 20
selfc = collections.Counter(); incl = collections.Counter(); up = collections.defaultdict(collections.Counter)
on = False; stack = []; n = 0
def flush():
    global n
    if on and stack:
        n += 1; f0 = stack[0]; selfc[f0] += 1
        up[f0][' <- '.join(f[:70] for f in stack[1:4])] += 1
        for f in set(stack): incl[f] += 1
with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if s.startswith('Stack,'):
            if on:
                p = [x.strip() for x in s.split(',', 5)]
                if len(p) == 6 and p[2] == tid: stack.append(p[5])
            continue
        flush(); on = False; stack = []
        if s.startswith('SampledProfile,'):
            p = [x.strip() for x in s.split(',')]
            on = len(p) > 3 and p[3] == tid
    flush()
c = lambda k: f'{k / secs / 10:5.1f}%c'
print(f'tid {tid}: {n} samples = {n / secs / 10:.1f}% of a core')
print('self:')
for f, k in selfc.most_common(8):
    print(f'  {c(k)} {f[:90]}')
    for u, v in up[f].most_common(3): print(f'           {c(v)} <- {u}')
print('inclusive (larp.exe):')
for f, k in [x for x in incl.most_common(400) if x[0].startswith('larp.exe')][:top]: print(f'  {c(k)} {f[:110]}')
