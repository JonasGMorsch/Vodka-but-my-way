"""Frame time by draws per frame (equal-load comparison of runs). Joins each 'frame pacing' line with
the draws per frame of the nearest 'frame presented' interval. usage: py -I fps_by_draws.py <log> [skip_s=120] [bucket=1000]"""
import sys, re, statistics as st, bisect
path = sys.argv[1]; skip = float(sys.argv[2]) if len(sys.argv) > 2 else 120; b = int(sys.argv[3]) if len(sys.argv) > 3 else 1000
def secs(ts):
    h, m, s = ts.split(':'); return int(h) * 3600 + int(m) * 60 + float(s)
pres, pace, t0, last = [], [], None, None
with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        if not re.match(r'\d\d:\d\d:\d\d', line[:12]): continue
        t = secs(line[:12]); t0 = t if t0 is None else t0
        m = re.search(r'\| draws=(\d+) \|', line)
        if m:
            pres.append((t, float(m.group(1)))); continue
        m = re.search(r'frame pacing: n=\d+ p50=([\d.]+)ms', line)
        if m and t - t0 >= skip: pace.append((t, float(m.group(1))))
ts = [p[0] for p in pres]
by = {}
for t, ms in pace:
    i = bisect.bisect_left(ts, t)
    c = [j for j in (i - 1, i) if 0 <= j < len(ts) and abs(ts[j] - t) < 2]
    if not c: continue
    d = pres[min(c, key=lambda j: abs(ts[j] - t))][1]
    by.setdefault(int(d // b) * b, []).append(ms)
for k in sorted(by):
    v = by[k]
    if len(v) >= 10: print(f'  draws {k:6}-{k+b-1:6}: n={len(v):5}  frame p50 median {st.median(v):6.1f} ms  ({1000/st.median(v):5.1f} fps)')
