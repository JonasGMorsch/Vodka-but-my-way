"""Reads an `xperf -a dumper` text dump (scripts/xperf_hot.ps1) for victory.exe: per-thread
sample counts, and for the busiest threads where the CPU was (self) and what was on the stack
(inclusive), as module+offset (the title image has no symbols).
usage: py -I xperf_hot.py <dump.txt> [threads=3]"""
import sys, collections

path = sys.argv[1]
nthreads = int(sys.argv[2]) if len(sys.argv) > 2 else 3
mods = set()
samples = collections.defaultdict(list)   # tid -> list of [pc, frame, frame, ...]
cur = None

with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if s.startswith('SampledProfile,'):
            cur = None
            if 'victory.exe (' in s:
                p = [x.strip() for x in s.split(',')]
                cur = [int(p[3]), int(p[4], 16)]
                samples[cur[0]].append(cur)
        elif s.startswith('Stack,'):
            if cur is not None:
                p = [x.strip() for x in s.split(',')]
                try:
                    if int(p[2]) == cur[0]:
                        cur.append(int(p[4], 16))
                except (ValueError, IndexError):
                    pass
        elif s.startswith(('I-DCStart,', 'I-Start,')) and 'victory.exe (' in s:
            p = [x.strip() for x in s.split(',')]
            try:
                mods.add((int(p[3], 16), int(p[4], 16), p[8].strip('"').split('\\')[-1]))
            except (ValueError, IndexError):
                pass
        else:
            cur = None if s.startswith(('CSwitch', 'ReadyThread')) else cur

mods = sorted(mods)
def name(a):
    for b, e, n in mods:
        if b <= a < e:
            return f"{n}+0x{a - b:x}"
    return "kernel" if a >= 0xffff000000000000 else f"0x{a:x}"

counts = collections.Counter({t: len(v) for t, v in samples.items()})
print(f"victory.exe samples: {sum(counts.values())}  (1 kHz: ~1000 a second for a thread busy all the time)")
for tid, n in counts.most_common(10):
    print(f"  tid {tid:6d}  {n:7d}")
for tid, n in counts.most_common(nthreads):
    rows = samples[tid]
    selfc = collections.Counter(name(r[1]) for r in rows)
    selfm = collections.Counter(name(r[1]).split('+')[0] for r in rows)
    inc = collections.Counter()
    for r in rows:
        inc.update(set(name(a) for a in r[2:]))
    print(f"\n=== tid {tid}: {n} samples")
    print("  self by module:", ", ".join(f"{m} {100*c/n:.0f}%" for m, c in selfm.most_common(6)))
    print("  self, top 12:")
    for f, c in selfc.most_common(12):
        print(f"    {100*c/n:5.1f}%  {f}")
    print("  on the stack (inclusive), top 20:")
    for f, c in inc.most_common(20):
        print(f"    {100*c/n:5.1f}%  {f}")
