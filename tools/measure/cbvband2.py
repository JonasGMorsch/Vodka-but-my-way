import re, statistics
d = open(r'@WORK@\victory-cache\logs\runL1b.err', encoding='utf-8', errors='replace').read()
txt = re.sub(r'\x1b\[[0-9;]*m', '', d)
evs = []
for l in txt.splitlines():
    m = re.search(r'(\d+:\d+:[\d.]+).*?per frame: (\d+) tables.*? in place', l)
    if m:
        h, mnt, s = m.group(1).split(':')
        evs.append((int(h)*3600+int(mnt)*60+float(s), int(m.group(2))))
rows = []
for l in txt.splitlines():
    m = re.search(r'(\d+:\d+:[\d.]+).*?(\d+\.\d+) fps.* (\d+) draws', l)
    if m:
        h, mm, s = m.group(1).split(':')
        rows.append((int(h)*3600+int(mm)*60+float(s), float(m.group(2)), int(m.group(3))))
print('fpsrows', len(rows), 'port5', len(evs))
import bisect
ts = [r[0] for r in rows]
bands = {'boot': [], 'transit': [], 'prison': [], 'deep': []}
for t, v in evs:
    i = bisect.bisect_left(ts, t) - 1
    if 0 <= i < len(rows):
        dr = rows[i][2]
        b = 'boot' if dr < 20 else 'transit' if dr < 4000 else 'prison' if dr <= 7500 else 'deep'
        bands[b].append(v)
for b, vs in bands.items():
    if vs: print('%s n=%d med=%d max=%d' % (b, len(vs), statistics.median(vs), max(vs)))
