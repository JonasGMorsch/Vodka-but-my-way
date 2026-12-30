"""DirectStorage latency over a run, from VICTORY_DSTORAGE_LOG (dsNNN.tsv) + runNNN.err (fps, draws).

py dslat.py NNN [--bucket S]

Per bucket of run time: fps/draws (host lines), requests done, MB written (destination), median and p90
of: queue wait (submitted -> started), execution (started -> done), status latency (status enqueued ->
written), title lag (written -> title saw it). Then the same for the transit window (first world frame
to prison) and prison, and the biggest requests.
"""
import sys, re, statistics as st, datetime as dt, collections

LOGS = r'@WORK@\victory-cache\logs'
n = sys.argv[1]
bucket = float(sys.argv[sys.argv.index('--bucket') + 1]) if '--bucket' in sys.argv else 10
HOST = re.compile(r'host: ([\d.]+) fps.*?(\d+) draws/frame')

t0 = None
host = []
for l in open(rf'{LOGS}\run{n}.err', encoding='utf-8', errors='replace'):
    l = re.sub(r'\x1b\[[0-9;]*m', '', l)
    m = re.match(r'(\S+)Z ', l)
    if not m:
        continue
    t = dt.datetime.fromisoformat(m[1][:26]).replace(tzinfo=dt.timezone.utc).timestamp()
    t0 = t if t0 is None else t0
    h = HOST.search(l)
    if h:
        host.append((t - t0, float(h[1]), int(h[2])))
w0 = next((i for i, x in enumerate(host) if x[2] >= 1000), 0)
p0 = next((i for i in range(w0, len(host) - 2) if all(host[j][2] >= 4000 for j in range(i, i + 3))), len(host) - 1)
transit = (host[w0][0], host[p0][0])
prison = (host[p0][0] + 30, host[p0][0] + 150)

R, S, P = [], [], []
for l in open(rf'{LOGS}\ds{n}.tsv', encoding='utf-8', errors='replace'):
    p = l.rstrip('\n').split('\t')
    try:
        if p[0] == 'R' and len(p) >= 13:
            enq, sub, sta, done = (int(x) / 1e3 - t0 for x in p[8:12])
            R.append(dict(lane=p[1], src=int(p[5]), dst=int(p[6]), opt=int(p[7], 16), enq=enq, sub=sub, sta=sta, done=done, err=p[12]))
        elif p[0] == 'S':
            S.append((int(p[3]) / 1e3 - t0, int(p[4]) / 1e3 - t0, p[1]))
        elif p[0] == 'P':
            P.append((int(p[2]) / 1e3 - t0, int(p[3]) / 1e3 - t0))
    except (ValueError, IndexError):
        pass


def q(xs, f):
    if not xs:
        return float('nan')
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(f * len(xs)))]


def summary(lo, hi):
    rs = [r for r in R if lo <= r['done'] < hi]
    ss = [s for s in S if lo <= s[1] < hi]
    ps = [p for p in P if lo <= p[1] < hi]
    hs = [h for h in host if lo <= h[0] < hi]
    span = max(hi - lo, 1e-9)
    wait = [1e3 * (r['sta'] - r['sub']) for r in rs]
    exe = [1e3 * (r['done'] - r['sta']) for r in rs]
    stl = [1e3 * (s[1] - s[0]) for s in ss]
    lag = [1e3 * (p[1] - p[0]) for p in ps]
    fps = st.median([h[1] for h in hs]) if hs else float('nan')
    dr = st.median([h[2] for h in hs]) if hs else 0
    busy = sum(r['done'] - r['sta'] for r in rs) / span
    return (f'fps {fps:5.1f} draws {dr:5.0f} | req/s {len(rs)/span:6.0f} MB/s {sum(r["dst"] for r in rs)/span/1e6:6.1f} '
            f'busy {busy:5.2f} | wait med {q(wait,.5):6.1f} p90 {q(wait,.9):6.1f} | exec med {q(exe,.5):5.1f} p90 {q(exe,.9):6.1f} '
            f'| status med {q(stl,.5):6.1f} p90 {q(stl,.9):6.1f} n/s {len(ss)/span:4.0f} | seen-lag med {q(lag,.5):5.1f} p90 {q(lag,.9):5.1f}')


print(f'run{n}: {len(R)} requests, {len(S)} status entries, {len(P)} seen; transit {transit[0]:.0f}-{transit[1]:.0f} s, prison from {host[p0][0]:.0f} s')
end = max([r['done'] for r in R] + [0])
t = 0.0
while t < end:
    print(f'{t:5.0f}s  ' + summary(t, t + bucket))
    t += bucket
print(f'\nTRANSIT {transit[0]:.0f}-{transit[1]:.0f}: ' + summary(*transit))
print(f'PRISON  {prison[0]:.0f}-{prison[1]:.0f}: ' + summary(*prison))
rs = [r for r in R if transit[0] <= r['done'] < transit[1]]
lanes = collections.Counter(r['lane'] for r in rs)
print('\ntransit requests by queue:', ', '.join(f'{k}:{v}' for k, v in lanes.most_common(8)))
print('transit biggest executions (ms, dst MB, src MB, opt):')
for r in sorted(rs, key=lambda r: r['sta'] - r['done'])[:10]:
    print(f'   {1e3*(r["done"]-r["sta"]):7.1f}  {r["dst"]/1e6:6.2f}  {r["src"]/1e6:6.2f}  {r["opt"]:x}  lane {r["lane"]}')
