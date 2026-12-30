Select-String -Path '@WORK@\victory-cache\setup-log.txt' -Pattern 'RUN#138' | ForEach-Object { $_.Line }
py -3 -c "
import re, statistics
d = open(r'@WORK@\victory-cache\logs\run138.err', encoding='utf-8', errors='replace').read()
txt = re.sub(r'\x1b\[[0-9;]*m', '', d)
print('device removed:', 'device removed' in txt)
rows = re.findall(r'(\d+\.\d+) fps, (\d+\.\d+) ms/frame \((.*?)preparing: (.*?)\)[, ] (\d+) draws', txt)
med = lambda v: round(statistics.median(v),1)
print('rows:', len(rows), 'maxdraws:', max([int(r[4]) for r in rows]) if rows else 0)
g = [r for r in rows if 4000 <= int(r[4]) <= 7500]
print('prison n=%d fps=%s' % (len(g), med(sorted(float(r[0]) for r in g)) if g else '-'))
"
