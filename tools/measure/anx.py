import re, statistics, sys
n = sys.argv[1] if len(sys.argv) > 1 else '71'
d = open(r'@WORK@\victory-cache\logs\run%s.err' % n, encoding='utf-8', errors='replace').read()
txt = re.sub(r'\x1b\[[0-9;]*m', '', d)
dev = re.findall(r'host GPU device removed[^\r\n]{0,60}', txt)
print('DEV:', dev[-1][:60] if dev else 'NONE (stable)')
rows = re.findall(r'(\d+\.\d+) fps, (\d+\.\d+) ms/frame \((.*?)preparing: (.*?)\)[, ] (\d+) draws', txt)
game = [r for r in rows if int(r[4]) > 4000]
fps = sorted([float(r[0]) for r in game])
print('game:', len(game), 'fps min/med/max:', fps[0], fps[len(fps)//2], fps[-1])
preps = [float(r[2]) for r in game]
cps = [(float(m.group(1)), float(m.group(2))) for r in game for m in [re.search(r'copies (\d+\.\d+) ms (\d+\.\d+) MB', r[3])] if m]
cbs = [(float(m.group(1)), float(m.group(2))) for r in game for m in [re.search(r'(\d+\.\d+) copying back (\d+\.\d+) MB', r[3])] if m]
gpus = [float(m.group(1)) for r in game for m in [re.search(r'; (\d+\.\d+) on the GPU', r[3])] if m]
med = lambda v: round(statistics.median(v), 1)
print('prep:', med(preps), 'cpy ms/MB:', med([x[0] for x in cps]), med([x[1] for x in cps]),
      'gpu:', med(gpus), 'cb ms/MB:', med([x[0] for x in cbs]), med([x[1] for x in cbs]))
last = ''
for l in txt.splitlines():
    if 'descriptor records the title copied' in l: last = l.strip()
m = re.search(r'([\d.]+) ms asking, ([\d.]+) reading and comparing, ([\d.]+) making', last)
print('asking/reading/making =', m.groups() if m else 'NOFIT')
