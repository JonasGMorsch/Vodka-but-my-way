import re, statistics
p = r'@WORK@\victory-cache\logs\run144.err'
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(p, encoding='utf-8', errors='replace').read())
print('device removed:', 'device removed' in txt)
rows = re.findall(r'(\d+\.\d+) fps, (\d+\.\d+) ms/frame \((.*?)preparing: (.*?)\)[, ] (\d+) draws', txt)
med = lambda v: round(statistics.median(v), 1) if v else '-'
g = [r for r in rows if 4000 <= int(r[4]) <= 7500]
print('prison n=%d fps=%s prep=%s' % (len(g), med(sorted(float(r[0]) for r in g)) if g else '-', med([float(r[2]) for r in g]) if g else '-'))
t = [r for r in rows if 20 <= int(r[4]) < 4000]
print('transit n=%d fps=%s' % (len(t), med(sorted(float(r[0]) for r in t)) if t else '-'))
print('total fps lines:', len(rows))
for pat in ['host memory pressure', 'staging deferred', 'no block of texture memory']:
    hits = [l.strip()[:160] for l in txt.splitlines() if pat in l]
    print('== %s: %d' % (pat, len(hits)))
    for h in list(dict.fromkeys(hits))[:3]:
        print('   ', h)
lines = open(r'@WORK@\victory-cache\setup-log.txt', encoding='utf-8', errors='replace').read().splitlines()
for l in lines[-4:]:
    print('LOG:', l)
