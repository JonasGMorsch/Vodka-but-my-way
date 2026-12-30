"""victory.exe samples per logical processor (share of that processor, 20 s trace) and in all.
usage: py -I xperf_cpus.py <dump> [cpu column, default 5]"""
import sys, collections
col = int(sys.argv[2]) if len(sys.argv) > 2 else 5
c, allc = collections.Counter(), collections.Counter()
with open(sys.argv[1], encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if s.startswith('SampledProfile,'):
            p = [x.strip() for x in s.split(',')]
            try: cpu = int(p[col])
            except (ValueError, IndexError): continue
            allc[cpu] += 1
            if 'victory.exe (' in s: c[cpu] += 1
secs = 20.0
print("cpu  victory%  all%")
for cpu in sorted(allc):
    print(f"{cpu:3d}  {c[cpu]/secs/10:7.1f}  {allc[cpu]/secs/10:5.1f}")
print(f"victory total: {sum(c.values())/secs/1000:.1f} cores")
