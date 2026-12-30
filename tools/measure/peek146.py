import re
p = r'@WORK@\victory-cache\logs\run146.err'
d = open(p, encoding='utf-8', errors='replace').read()
txt = re.sub(r'\x1b\[[0-9;]*m', '', d)
print('device removed:', 'device removed' in txt)
rows = re.findall(r'(\d+\.\d+) fps, (\d+\.\d+) ms/frame \((.*?)preparing: (.*?)\)[, ] (\d+) draws', txt)
print('fps lines:', len(rows))
g = [r for r in rows if 4000 <= int(r[4]) <= 7500]
import statistics
if g:
    print('prison so far: n=%d med=%s' % (len(g), round(statistics.median(sorted(float(r[0]) for r in g)), 1)))
for pat in ['copy queue', 'queue2', 'landing buffer', 'no room', 'held[', 'order_done']:
    hits = list(dict.fromkeys(l.strip()[:220] for l in txt.splitlines() if pat in l.lower()))
    print('== %s: %d' % (pat, len(hits)))
    for h in hits[-2:]:
        print('   ', h)
