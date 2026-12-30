"""Streaming-log analyzer (VICTORY_DSTORAGE_LOG). Usage: py stream.py runNN [window_s=10]

Lines: R lane seq file offset src dst options enq sub start done hr
       S array seq enqueued written ; P array written seen ; F file kept ; M now <15 costs>
Per window: requests, MB read/written, kinds, wait-in-queue (start-sub), exec (done-start),
title-side (sub-enq), status written->seen by title; mapping calls cost.
"""
import sys, statistics as st, collections, os

run = sys.argv[1]
win = int(sys.argv[2]) if len(sys.argv) > 2 else 10
path = rf'@WORK@\victory-cache\logs\{run}.stream.tsv'
R, P, M, F = [], [], [], {}
for line in open(path, encoding='utf-8', errors='replace'):
    f = line.rstrip('\n').split('\t')
    try:
        if f[0] == 'R' and len(f) >= 13:
            R.append((int(f[1]), int(f[2]), f[3], int(f[4]), int(f[5]), int(f[6]), int(f[7], 16),
                      int(f[8]), int(f[9]), int(f[10]), int(f[11]), f[12]))
        elif f[0] == 'P':
            P.append((int(f[2]), int(f[3])))
        elif f[0] == 'M':
            M.append([int(x) for x in f[1:]])
        elif f[0] == 'F':
            F[f[1]] = f[2] if len(f) > 2 else ''
    except ValueError:
        pass
if not R:
    sys.exit('no requests')
t0 = min(r[7] for r in R if r[7] > 0)


def pct(xs, p):
    if not xs:
        return 0
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(len(xs) * p))]


def kind(o):
    if o & (0xf << 1):
        return 'bcpack'
    if o & 1:
        return 'zlib'
    return 'raw'


print(f'{run}: {len(R)} requests, {len(P)} status seen, {len(M)} map seconds, {len(F)} files')
print('win_s  req   srcMB  dstMB  zlib bcpk raw pages | queue_ms p50/p95/max | exec_ms p50/p95/max | sub-enq p50/p95 | seen_ms p50/p95/max | fail')
by = collections.defaultdict(list)
for r in R:
    by[(r[10] - t0) // 1000 // win].append(r)
pby = collections.defaultdict(list)
for w, s in P:
    pby[(s - t0) // 1000 // win].append(s - w)
for k in sorted(set(by) | set(pby)):
    rs = by.get(k, [])
    q = [r[9] - r[8] for r in rs if r[8]]
    e = [r[10] - r[9] for r in rs]
    se = [r[8] - r[7] for r in rs if r[7] and r[8]]
    kc = collections.Counter(kind(r[6]) for r in rs)
    pg = sum(1 for r in rs if r[6] & (1 << 21))
    ps = pby.get(k, [])
    fail = sum(1 for r in rs if r[11] not in ('0', ''))
    print(f'{k*win:5d} {len(rs):5d} {sum(r[4] for r in rs)/1e6:7.1f} {sum(r[5] for r in rs)/1e6:6.1f} '
          f'{kc["zlib"]:5d} {kc["bcpack"]:4d} {kc["raw"]:4d} {pg:5d} | {pct(q,.5):5d} {pct(q,.95):5d} {max(q,default=0):5d} | '
          f'{pct(e,.5):5d} {pct(e,.95):5d} {max(e,default=0):5d} | {pct(se,.5):4d} {pct(se,.95):5d} | '
          f'{pct(ps,.5):5d} {pct(ps,.95):5d} {max(ps,default=0):6d} | {fail}')

print('\nexec ms by kind (all): ')
for kd in ('raw', 'zlib', 'bcpack'):
    e = [r[10] - r[9] for r in R if kind(r[6]) == kd]
    mb = [r[5] for r in R if kind(r[6]) == kd]
    if e:
        print(f'  {kd:6s} n={len(e):6d} p50={pct(e,.5)} p95={pct(e,.95)} max={max(e)}  dstMB={sum(mb)/1e6:.0f}  '
              f'MB/s per worker={sum(mb)/1e3/max(1,sum(e)):.0f}')
print('\nmapping (per second; calls pages ms maxms waitms | alias n ms | unmap n ms | split n ms | map n ms | commit n ms):')
if M:
    cols = list(zip(*[m[1:] for m in M]))
    names = ['calls', 'pages', 'ms', 'maxms', 'waitms', 'alias_n', 'alias_ms', 'unmap_n', 'unmap_ms', 'split_n', 'split_ms', 'map_n', 'map_ms', 'commit_n', 'commit_ms', 'al_pages', 'al_same', 'al_empty', 'al_runon']
    for n, c in zip(names, cols):
        print(f'  {n:9s} sum={sum(c):8d} p50/s={pct(list(c),.5):6d} p95/s={pct(list(c),.95):6d} max/s={max(c):6d}')
    print('  busiest seconds (ms in mapping):')
    for m in sorted(M, key=lambda m: -m[3])[:8]:
        print(f'    t={(m[0]-t0)/1000:7.1f}s ' + ' '.join(str(x) for x in m[1:]))
print('\ntop files by dst MB:')
fc = collections.Counter()
for r in R:
    fc[r[2]] += r[5]
for fid, b in fc.most_common(8):
    print(f'  {b/1e6:8.0f} MB  {F.get(fid, fid)[:100]}')
