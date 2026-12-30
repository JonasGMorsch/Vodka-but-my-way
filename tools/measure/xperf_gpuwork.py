"""GPU busy from DxgKrnl GpuWork events in an xperf dumper text: per context and in all (union),
plus NodePerfData clocks. Records: start times carry bit 63, end times do not (QPC units).
usage: py -I xperf_gpuwork.py <dump>"""
import sys, collections
ivs = collections.defaultdict(list); freq = collections.defaultdict(list)
with open(sys.argv[1], encoding='utf-8', errors='replace') as fh:
    for line in fh:
        if line.startswith('Microsoft-Windows-DxgKrnl/GpuWork/win:Info,') and 'TimeStamp' not in line:
            p = line.split(',')
            ctx = p[9].strip()
            vals = [int(v) for v in line[line.index('[') + 1:line.rindex(']')].split(':')]
            st = None
            for v in vals:
                if v < 0:
                    st = v & ((1 << 63) - 1)
                elif st is not None:
                    ivs[ctx].append((st, v)); st = None
        elif line.startswith('Microsoft-Windows-DxgKrnl/NodePerfData/win:Info,') and 'TimeStamp' not in line:
            p = [x.strip() for x in line.split(',')]
            freq[p[10]].append(int(p[12]) / 1e6)
alls = sorted(i for v in ivs.values() for i in v)
if not alls:
    print('no GpuWork records'); sys.exit()
t0, t1 = alls[0][0], max(e for _, e in alls)
span = t1 - t0
def union(l):
    tot, cs, ce = 0, None, None
    for s, e in sorted(l):
        if cs is None or s > ce:
            if cs is not None: tot += ce - cs
            cs, ce = s, e
        else: ce = max(ce, e)
    return tot + (ce - cs if cs is not None else 0)
print(f'span {span/1e7:.2f} s (QPC 10 MHz assumed), records {len(alls)}')
for c, l in sorted(ivs.items(), key=lambda kv: -union(kv[1]))[:12]:
    print(f'  ctx {c}: busy {100*union(l)/span:5.1f}%  packets {len(l)}  mean {sum(e-s for s,e in l)/len(l)/10:.0f} us')
print(f'any context busy (union): {100*union(alls)/span:.1f}%')
for n, f in sorted(freq.items()):
    print(f'node {n} clock MHz: n={len(f)} min {min(f):.0f} mean {sum(f)/len(f):.0f} max {max(f):.0f}')
