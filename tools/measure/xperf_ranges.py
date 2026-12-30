"""Per thread: share of samples whose stack holds a victory.exe offset in each named range.
usage: py -I xperf_ranges.py <dump> name=lo-hi [name=lo-hi ...]  (hex offsets)"""
import sys, collections
path = sys.argv[1]
ranges = [(a.split('=')[0], *[int(x, 16) for x in a.split('=')[1].split('-')]) for a in sys.argv[2:]]
mods, samples, cur = set(), collections.defaultdict(list), None
with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if s.startswith('SampledProfile,'):
            cur = None
            if 'victory.exe (' in s:
                p = [x.strip() for x in s.split(',')]
                cur = [int(p[3]), int(p[4], 16)]; samples[cur[0]].append(cur)
        elif s.startswith('Stack,'):
            if cur is not None:
                p = [x.strip() for x in s.split(',')]
                try:
                    if int(p[2]) == cur[0]: cur.append(int(p[4], 16))
                except (ValueError, IndexError): pass
        elif s.startswith(('I-DCStart,', 'I-Start,')) and 'victory.exe (' in s:
            p = [x.strip() for x in s.split(',')]
            try: mods.add((int(p[3], 16), int(p[4], 16), p[8].strip('"').split(chr(92))[-1]))
            except (ValueError, IndexError): pass
exe = next(b for b, e, n in mods if n.lower() == 'victory.exe')
hits = collections.defaultdict(collections.Counter)
for tid, rows in samples.items():
    for r in rows:
        offs = [a - exe for a in r[1:]]
        for n, lo, hi in ranges:
            if any(lo <= o < hi for o in offs): hits[tid][n] += 1
secs = 20.0
for n, lo, hi in ranges:
    print(f"== {n}: total {sum(h[n] for h in hits.values())/secs/10:.1f}% of a core")
    for tid, h in sorted(hits.items(), key=lambda kv: -kv[1][n])[:5]:
        if h[n]: print(f"   tid {tid:6d}  {h[n]/secs/10:5.1f}% of a core  (thread busy {len(samples[tid])/secs/10:.1f}%)")
