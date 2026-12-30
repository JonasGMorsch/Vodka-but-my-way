import re, statistics
for nn in ['run170', 'run174']:
    txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\%s.err' % nn, encoding='utf-8', errors='replace').read())
    rows = re.findall(r'(\d+\.\d+) fps, (\d+\.\d+) ms/frame \((.*?)preparing: (.*?)\)[, ] (\d+) draws', txt)
    g = [r for r in rows if 4000 <= int(r[4]) <= 7500]
    def med(f):
        v = sorted(f(r) for r in g)
        return round(statistics.median(v), 1) if v else '-'
    fps = med(lambda r: float(r[0]))
    prep = med(lambda r: float(r[2]))
    gpu = med(lambda r: float(re.search(r'; ([\d.]+) on the GPU', r[3]).group(1)) if re.search(r'; ([\d.]+) on the GPU', r[3]) else 0)
    cb = med(lambda r: float(re.search(r'([\d.]+) copying back', r[3]).group(1)) if re.search(r'([\d.]+) copying back', r[3]) else 0)
    cpy = med(lambda r: float(re.search(r'copies ([\d.]+) ms', r[3]).group(1)) if re.search(r'copies ([\d.]+) ms', r[3]) else 0)
    print('%s prison n=%d fps=%s prep=%s gpuwait=%s copyback=%s copies=%s' % (nn, len(g), fps, prep, gpu, cb, cpy))
