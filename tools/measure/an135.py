import re, statistics
d = open(r'@WORK@\victory-cache\logs\run135.err', encoding='utf-8', errors='replace').read()
txt = re.sub(r'\x1b\[[0-9;]*m', '', d)
rows = re.findall(r'(\d+\.\d+) fps, (\d+\.\d+) ms/frame \((.*?)preparing: (.*?)\)[, ] (\d+) draws', txt)
med = lambda v: round(statistics.median(v),1)
g = [r for r in rows if 4000 <= int(r[4]) <= 7500]
print('prison-band n=%d fps=%s prep=%s' % (len(g), med(sorted(float(r[0]) for r in g)) if g else '-', med([float(r[2]) for r in g]) if g else '-'))
for r in g[:12]:
    print(' ', r[0], 'fps draws', r[4])
n = 0
for l in txt.splitlines():
    if 'renderer port 5' in l and 'per frame' in l:
        s = l.strip()
        i = s.find('per frame:')
        print('PORT5:', s[i:i+250])
        n += 1
        if n >= 2:
            break
