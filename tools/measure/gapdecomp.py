import re, statistics
med = lambda v: round(statistics.median(v), 1) if v else '-'
def band(nn, lo=4000, hi=7500):
    txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\%s.err' % nn, encoding='utf-8', errors='replace').read())
    rows = re.findall(r'(\d+\.\d+) fps, (\d+\.\d+) ms/frame \((.*?)preparing: (.*?)\)[, ] (\d+) draws', txt)
    g = [r for r in rows if lo <= int(r[4]) <= hi]
    fps = sorted(float(r[0]) for r in g)
    def comp(pat, grp=(1, 2)):
        ms = [float(m.group(grp[0])) for r in g for m in [re.search(pat, r[3])] if m]
        mb = [float(m.group(grp[1])) for r in g for m in [re.search(pat, r[3])] if m]
        return med(ms), med(mb)
    cpy = comp(r'copies (\d+\.\d+) ms ([\d.]+) MB')
    tex = comp(r'textures (\d+\.\d+) ms ([\d.]+) MB')
    gpu = [float(m.group(1)) for r in g for m in [re.search(r'; (\d+\.\d+) on the GPU', r[3])] if m]
    cb = comp(r'(\d+\.\d+) copying back ([\d.]+) MB')
    ask = [float(m.group(1)) for r in g for m in [re.search(r'([\d.]+) ms asking', r[3])] if m]
    print('%s prison n=%d fps=%s total~%sms | prep=%s | cop=%s/%s tex=%s/%s ask=%s | gpu=%s | cb=%s/%s' % (
        nn, len(g), med(fps), round(1000/med(fps),1) if fps else '-', med([float(r[2]) for r in g]),
        cpy[0], cpy[1], tex[0], tex[1], med(ask), med(gpu), cb[0], cb[1]))
band('runL1b')
band('run144')
band('run140')
