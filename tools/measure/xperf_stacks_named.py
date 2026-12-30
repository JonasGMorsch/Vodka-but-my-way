"""Per-thread CPU of one process from an `xperf -a dumper -symbols` text, using the symbol names
xperf prints (Image!Function): each thread's start function, its self functions (where the sample
landed) and inclusive functions (anywhere on the sampled stack).
usage: py -I xperf_stacks_named.py <dump> <process.exe> [threads=8] [top=15]"""
import sys, collections
path, proc = sys.argv[1], sys.argv[2].lower()
nthreads = int(sys.argv[3]) if len(sys.argv) > 3 else 8
top = int(sys.argv[4]) if len(sys.argv) > 4 else 15

def fn(s):
    s = s.strip()
    # Collapse per-address names of an image without symbols to the image alone.
    if '!0x' in s:
        return s.split('!')[0] + '!?'
    return s

samples = collections.Counter()
start = {}
self_c = collections.defaultdict(collections.Counter)
incl_c = collections.defaultdict(collections.Counter)
pending = None  # (ts, tid) of the last sample of ours, whose stack lines follow
seen = set()
t0 = t1 = None
with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if s.startswith('SampledProfile,'):
            p = [x.strip() for x in s.split(',')]
            if len(p) < 8 or not p[1].isdigit():
                pending = None
                continue
            if proc + ' (' not in p[2].lower():
                pending = None
                continue
            ts, tid = int(p[1]), int(p[3])
            t0 = ts if t0 is None else t0
            t1 = ts
            samples[tid] += 1
            start.setdefault(tid, fn(p[6]))
            self_c[tid][fn(p[7])] += 1
            pending = (ts, tid)
            seen = set()
        elif s.startswith('Stack,') and pending:
            p = [x.strip() for x in s.split(',', 5)]
            if len(p) < 6 or not p[1].isdigit():
                continue
            if (int(p[1]), int(p[2])) != pending:
                continue
            f = fn(p[5])
            if f.startswith('ntoskrnl.exe!Etw') or f.startswith('ntoskrnl.exe!KeExpandKernelStack'):
                continue
            if f not in seen:
                seen.add(f)
                incl_c[pending[1]][f] += 1
        elif not s.startswith('Stack,'):
            pending = None if not s.startswith('SampledProfile') else pending

span = (t1 - t0) / 1e6 if t0 is not None and t1 > t0 else 1.0
total = sum(samples.values())
print(f'{proc}: {total} samples over {span:.1f} s = {total / span / 1000:.1f} cores busy (1 kHz)')
for tid, n in samples.most_common(nthreads):
    print(f'\n=== tid {tid}: {n} samples = {n / span / 10:.0f}% of a core; starts at {start[tid]}')
    print('  self:')
    for f, c in self_c[tid].most_common(top):
        print(f'    {100 * c / n:5.1f}%  {f}')
    print('  inclusive:')
    for f, c in incl_c[tid].most_common(top + 10):
        print(f'    {100 * c / n:5.1f}%  {f}')
