"""victory.exe CPU per thread with thread names (last field of T-DCStart/T-Start), from an xperf
dumper text with SampledProfile at 1 kHz. Prints busiest threads and totals per name group
(name with trailing digits removed). usage: py -I xperf_named.py <dump> [seconds=20] [top=30]"""
import sys, re, collections
path = sys.argv[1]; secs = float(sys.argv[2]) if len(sys.argv) > 2 else 20; top = int(sys.argv[3]) if len(sys.argv) > 3 else 30
names, cnt = {}, collections.Counter(); first = last = None
with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if s.startswith(('T-DCStart,', 'T-Start,')) and 'victory.exe (' in s:
            p = [x.strip() for x in s.split(',')]
            names[int(p[3])] = p[-1].strip('"')
        elif s.startswith('SampledProfile,') and 'victory.exe (' in s:
            p = [x.strip() for x in s.split(',')]
            cnt[int(p[3])] += 1
            t = int(p[1]); first = t if first is None else first; last = t
span = (last - first) / 1e6 if first is not None and last > first else secs
ms = 1000.0 / 1000  # 1 kHz: one sample = 1 ms
print(f'victory.exe samples {sum(cnt.values())} over {span:.1f} s = {sum(cnt.values())/span/1000:.1f} cores busy')
groups = collections.Counter(); gn = collections.Counter()
for tid, n in cnt.items():
    g = re.sub(r'[-_ ]?\d+$', '', names.get(tid, '?')); groups[g] += n; gn[g] += 1
print('by name group (cores busy, threads):')
for g, n in groups.most_common(25):
    print(f'  {g:34} {n/span/1000:5.2f} cores  {gn[g]:3} threads')
print(f'busiest threads (% of one core):')
for tid, n in cnt.most_common(top):
    print(f'  {tid:6} {names.get(tid, "?"):34} {100*n/span/1000:5.1f}%')
