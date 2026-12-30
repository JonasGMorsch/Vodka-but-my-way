import re, statistics
d = open(r'@WORK@\victory-cache\logs\run142.err', encoding='utf-8', errors='replace').read()
txt = re.sub(r'\x1b\[[0-9;]*m', '', d)
rows = re.findall(r'(\d+\.\d+) fps, (\d+\.\d+) ms/frame \((.*?)preparing: (.*?)\)[, ] (\d+) draws', txt)
med = lambda v: round(statistics.median(v), 1) if v else '-'
g = [r for r in rows if 4000 <= int(r[4]) <= 7500]
print('prison n=%d fps=%s prep=%s' % (len(g), med(sorted(float(r[0]) for r in g)) if g else '-', med([float(r[2]) for r in g]) if g else '-'))
t = [r for r in rows if 20 <= int(r[4]) < 4000]
print('transit n=%d fps=%s' % (len(t), med(sorted(float(r[0]) for r in t)) if t else '-'))
for pat in ['filler words', 'views kept', 'distinct views']:
    hits = list(dict.fromkeys([l.strip() for l in txt.splitlines() if pat in l]))
    print('== %s : %d' % (pat, len(hits)))
    for h in hits[:2]:
        print('  ', h[:250])
