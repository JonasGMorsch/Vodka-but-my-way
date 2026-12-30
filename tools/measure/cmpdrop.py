import re, statistics
med = lambda v: round(statistics.median(v), 1) if v else '-'
for nn in ['runL1b', 'run144', 'run140']:
    txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\%s.err' % nn, encoding='utf-8', errors='replace').read())
    rows = re.findall(r'dropped ([\d.]+) without a host pipeline \(([\d\w. ]+) being made\)', txt)
    dr = sorted(float(r[0]) for r in rows)
    print('%s: fps-lines=%d dropped med=%s max=%s | being-made samples: %s' % (
        nn, len(dr), med(dr), max(dr) if dr else '-', list(dict.fromkeys(r[1] for r in rows))[:4]))
    comp = [l.strip()[:150] for l in txt.splitlines() if 'pipeline shaders=[compute' in l]
    print('   compute-shader lines: %d e.g. %s' % (len(comp), comp[0][-100:] if comp else '-'))
