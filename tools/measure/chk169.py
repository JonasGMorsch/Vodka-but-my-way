import re
p = r'@WORK@\victory-cache\logs\run169.err'
d = open(p, encoding='utf-8', errors='replace').read()
txt = re.sub(r'\x1b\[[0-9;]*m', '', d)
print('lines:', len(txt.splitlines()))
print('device removed:', 'device removed' in txt)
rows = re.findall(r'(\d+\.\d+) fps, (\d+\.\d+) ms/frame \((.*?)preparing: (.*?)\)[, ] (\d+) draws', txt)
print('fps lines:', len(rows))
import statistics
g = [r for r in rows if 4000 <= int(r[4]) <= 7500]
if g:
    print('prison n=%d med=%s' % (len(g), round(statistics.median(sorted(float(r[0]) for r in g)), 1)))
for pat in ['levels on demand', 'reserved', 'tiles', 'unmapped', 'waiting for their memory', 'blurry', 'black']:
    hits = list(dict.fromkeys(l.strip()[:200] for l in txt.splitlines() if pat in l.lower()))
    print('== %s: %d' % (pat, len(hits)))
    for h in hits[-2:]:
        print('   ', h)
