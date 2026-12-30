# Per-frame-line timeline extractor: python timeline_json.py runA runB ... > out.json
import re, sys, json, statistics
ANSI = re.compile(r'\x1b\[[0-9;]*m')
ROW = re.compile(r'(\d\d:\d\d:\d\d)\.\d+Z\s+INFO victory_gpu::host: (\d+\.\d+) fps, (\d+\.\d+) ms/frame \(([\d.]+) preparing: copies ([\d.]+) ms ([\d.]+) MB, textures ([\d.]+) ms ([\d.]+) MB; ([\d.]+) on the GPU; ([\d.]+) copying back ([\d.]+) MB\), (\d+) draws')
ASY = re.compile(r'(\d\d:\d\d:\d\d)\.\d+Z.*VICTORY_ASYNC_SUBMIT\): ([\d.]+) in.*?that thread worked ([\d.]+) ms; threads of the title waited ([\d.]+) ms for room in the line, ([\d.]+) ms at presents')
out = {}
for nn in sys.argv[1:]:
    rows, asy = [], []
    t0 = None
    for line in open(r'@WORK@\victory-cache\logs\%s.err' % nn, encoding='utf-8', errors='replace'):
        if 'victory_gpu::host' not in line and 'ASYNC_SUBMIT)' not in line: continue
        line = ANSI.sub('', line)
        m = ROW.search(line)
        if m:
            h, mi, s = map(int, m.group(1).split(':')); t = h*3600+mi*60+s
            t0 = t if t0 is None else t0
            v = [float(x) for x in m.groups()[1:]]
            fps, ms, prep, cms, cmb, tms, tmb, gpu, cb, cbmb, draws = v
            rows.append(dict(t=t-t0, fps=fps, ms=ms, prep=prep, copies=cms, copiesMB=cmb, tex=tms, gpu=gpu, cb=cb, cbMB=cbmb, draws=int(draws), dead=round(max(0, ms-prep-gpu-cb), 1)))
    out[nn] = rows
    pr = [r for r in rows if 4000 <= r['draws'] <= 7500]
    md = lambda k: round(statistics.median([r[k] for r in pr]), 1) if pr else None
    print(nn, 'rows', len(rows), 'prison n', len(pr), {k: md(k) for k in ['fps','ms','prep','copies','tex','gpu','cb','dead','draws']}, file=sys.stderr)
json.dump(out, sys.stdout)
