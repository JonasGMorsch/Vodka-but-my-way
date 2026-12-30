import re, statistics
d = open(r'@WORK@\victory-cache\logs\runL1b.err', encoding='utf-8', errors='replace').read()
txt = re.sub(r'\x1b\[[0-9;]*m', '', d)
def ts(s):
    h, m, sec = s.split(':')
    return int(h) * 3600 + int(m) * 60 + float(sec)
frames = []
for l in txt.splitlines():
    m = re.search(r'(\d+:\d+:[\d.]+).*?(\d+\.\d+) fps.* (\d+) draws', l)
    if m:
        frames.append((ts(m.group(1)), float(m.group(2)), int(m.group(3))))
ports = []
for l in txt.splitlines():
    m = re.search(r'(\d+:\d+:[\d.]+).*?per frame: (\d+) tables.*?in place', l)
    if m:
        ports.append((ts(m.group(1)), int(m.group(2))))
print('frames:', len(frames), 'port5:', len(ports))
def band(draws):
    if draws < 20: return 'boot'
    if draws < 4000: return 'transit'
    if draws <= 7500: return 'prison'
    return 'deep'
import bisect
ft = [f[0] for f in frames]
by = {}
for t, v in ports:
    i = bisect.bisect_left(ft, t) - 1
    if 0 <= i < len(frames):
        b = band(frames[i][2])
        by.setdefault(b, []).append(v)
for b, vs in by.items():
    print('%s n=%d med=%d max=%d' % (b, len(vs), statistics.median(vs), max(vs)))
