import re, statistics
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run172.err', encoding='utf-8', errors='replace').read())
print('device removed:', 'device removed' in txt)
rows = re.findall(r'(\d+\.\d+) fps, (\d+\.\d+) ms/frame \((.*?)preparing: (.*?)\)[, ] (\d+) draws', txt)
g = [r for r in rows if 4000 <= int(r[4]) <= 7500]
print('prison n=%d med=%s' % (len(g), round(statistics.median(sorted(float(r[0]) for r in g)), 1) if g else '-'))
for l in txt.splitlines():
    if 'preparing per frame' in l:
        print(l.strip()[:1600])
        break
