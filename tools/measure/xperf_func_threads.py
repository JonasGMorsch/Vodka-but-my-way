"""Which threads spend samples in a function (inclusive), for one process, from an xperf dumper text.
usage: py -I xperf_func_threads.py <dump> <process.exe> <substring> [top=10]"""
import sys, collections
path, proc, key = sys.argv[1], sys.argv[2].lower(), sys.argv[3]; top = int(sys.argv[4]) if len(sys.argv) > 4 else 10
tot = collections.Counter(); hit = collections.Counter(); names = {}; cur = None; seen = False; t0 = t1 = None
with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if s.startswith(('T-DCStart,', 'T-Start,')) and proc + ' (' in s.lower():
            p = [x.strip() for x in s.split(',')]; names[int(p[3])] = p[-1].strip('"')
        elif s.startswith('SampledProfile,'):
            p = [x.strip() for x in s.split(',')]
            cur = int(p[3]) if len(p) >= 8 and p[1].isdigit() and proc + ' (' in p[2].lower() else None
            if cur is not None:
                ts = int(p[1]); t0 = ts if t0 is None else t0; t1 = ts
                tot[cur] += 1; seen = key in p[7]
                if seen: hit[cur] += 1
        elif s.startswith('Stack,') and cur is not None:
            if not seen and key in s: seen = True; hit[cur] += 1
        else:
            cur = None
span = (t1 - t0) / 1e6
print(f'{sum(hit.values())} samples in {key!r} over {span:.1f} s')
for tid, n in hit.most_common(top):
    print(f'  tid {tid} {names.get(tid, "?")[:40]:40} {n/span:7.1f} ms/s in it, thread busy {tot[tid]/span:6.1f} ms/s')
