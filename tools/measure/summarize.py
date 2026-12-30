"""Run-end summary: one table-ready block per run. Usage: py summarize.py 144"""
import re, statistics, sys
n = sys.argv[1] if len(sys.argv) > 1 else '144'
base = r'@WORK@\victory-cache\logs\run%s' % n
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(base + '.err', encoding='utf-8', errors='replace').read())
med = lambda v: round(statistics.median(v), 1) if v else '-'
print('=== run%s ===' % n)
print('device removed:', 'device removed' in txt)
rows = re.findall(r'(\d+\.\d+) fps, (\d+\.\d+) ms/frame \((.*?)preparing: (.*?)\)[, ] (\d+) draws', txt)
for band, lo, hi in [('prison', 4000, 7500), ('transit', 20, 4000), ('deep', 7500, 10**9)]:
    g = [r for r in rows if lo <= int(r[4]) <= hi]
    if not g:
        print('%-8s n=0' % band)
        continue
    fps = sorted(float(r[0]) for r in g)
    prep = med([float(r[2]) for r in g])
    cps = [m for r in g for m in [re.search(r'copies (\d+\.\d+) ms (\d+\.\d+) MB', r[3])] if m]
    cbs = [m for r in g for m in [re.search(r'(\d+\.\d+) copying back (\d+\.\d+) MB', r[3])] if m]
    print('%-8s n=%-3d fps med=%s (min %s max %s) prep=%s cpy=%s/%sMB cb=%s/%sMB' % (
        band, len(g), med(fps), fps[0], fps[-1], prep,
        med([float(m.group(1)) for m in cps]) if cps else '-', med([float(m.group(2)) for m in cps]) if cps else '-',
        med([float(m.group(1)) for m in cbs]) if cbs else '-', med([float(m.group(2)) for m in cbs]) if cbs else '-'))
for pat in ['renderer port 1 (VICTORY_PORT_CONSTANTS=1)', 'renderer port 5', 'slots told',
            'title memory in place', 'page pool in place']:
    hits = list(dict.fromkeys(l.strip() for l in txt.splitlines() if pat in l))
    if hits:
        print('--- %s (%d) ---' % (pat, len(hits)))
        print('   ', hits[-1][:250])
for pat in ['host memory pressure', 'no block of texture memory', 'device removed']:
    k = sum(1 for l in txt.splitlines() if pat in l)
    if k:
        print('WARN %s x%d' % (pat, k))
print('--- slow frames (fps<6, draws 3000-8000): accounted vs missing ---')
slow = [r for r in rows if float(r[0]) < 6.0 and 3000 <= int(r[4]) <= 8000]
for r in slow[:10]:
    total = float(r[1])
    mprep = re.search(r'copies (\d+\.\d+) ms ([\d.]+) MB', r[3])
    mtex = re.search(r'textures (\d+\.\d+) ms ([\d.]+) MB', r[3])
    mgpu = re.search(r'; (\d+\.\d+) on the GPU', r[3])
    mcb = re.search(r'(\d+\.\d+) copying back', r[3])
    parts = sum(float(m.group(1)) for m in [mprep, mtex, mgpu, mcb] if m)
    print('  %s fps %s ms draws=%s prep=%s cop=%s/%sMB tex=%s/%sMB gpu=%s cb=%s MISSING=%s ms' % (
        r[0], r[1], r[4], r[2],
        mprep.group(1) if mprep else '-', (mprep.group(2)) if mprep else '-',
        mtex.group(1) if mtex else '-', (mtex.group(2)) if mtex else '-',
        mgpu.group(1) if mgpu else '-', mcb.group(1) if mcb else '-',
        round(total - float(r[2]) - (float(mgpu.group(1)) if mgpu else 0) - (float(mcb.group(1)) if mcb else 0), 1)))
try:
    ulines = [l for l in open(base + '.usage', encoding='utf-8', errors='replace').read().splitlines() if not l.startswith('#')]
    if ulines:
        def col(pat):
            vs = [float(m.group(1)) for l in ulines for m in [re.search(pat, l)] if m]
            return (vs[0], max(vs), vs[-1]) if vs else ('-', '-', '-')
        s0, smax, sl = col(r'S=([\d.]+)')
        d0, dmax, dl = col(r'D=([\d.]+)')
        c0, cmax, cl = col(r'C=([\d.]+)')
        p0, pmax, pl = col(r'P=([\d.]+)')
        print('VRAM/RAM: shared start/max/last=%s/%s/%s GB | dedicated=%s/%s/%s GB | commit=%s/%s/%s GB | priv=%s/%s/%s GB (samples=%d)' % (
            s0, smax, sl, d0, dmax, dl, c0, cmax, cl, p0, pmax, pl, len(ulines)))
except FileNotFoundError:
    print('usage: no file')
