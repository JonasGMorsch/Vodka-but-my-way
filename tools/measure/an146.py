import re, statistics
med = lambda v: round(statistics.median(v), 1) if v else '-'
p = r'@WORK@\victory-cache\logs\run146.err'
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(p, encoding='utf-8', errors='replace').read())
print('device removed:', 'device removed' in txt)
rows = re.findall(r'(\d+\.\d+) fps, (\d+\.\d+) ms/frame \((.*?)preparing: (.*?)\)[, ] (\d+) draws', txt)
print('fps lines:', len(rows))
for band, lo, hi in [('prison', 4000, 7500), ('transit', 20, 4000)]:
    g = [r for r in rows if lo <= int(r[4]) <= hi]
    fps = sorted(float(r[0]) for r in g) if g else []
    print('%s n=%d fps=%s prep=%s' % (band, len(g), med(fps) if fps else '-', med([float(r[2]) for r in g]) if g else '-'))
print('--- queue2 lines with uploads>0 or fetches>=2 ---')
n = 0
for l in txt.splitlines():
    if 'queue2: the copy queues' in l:
        m1 = re.search(r'fetches.*?: ([\d.]+) jobs, ([\d.]+) MB', l)
        m2 = re.search(r'sent up: ([\d.]+) jobs, ([\d.]+) MB', l)
        m3 = re.search(r'landing buffers on the card: (\d+) MB, ([\d.]+) sends found no room', l)
        f, u = float(m1.group(1)), float(m2.group(1))
        if u > 0 or f >= 2:
            n += 1
            if n <= 4:
                print('  F=%s/%sMB U=%s/%sMB land=%sMB noroom=%s' % (m1.group(1), m1.group(2), m2.group(1), m2.group(2), m3.group(1), m3.group(2)))
print('active-lane lines:', n)
print('--- beside ---')
for l in list(dict.fromkeys(l.strip()[:200] for l in txt.splitlines() if 'beside later' in l))[-2:]:
    print('  ', l)
