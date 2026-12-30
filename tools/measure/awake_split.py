# Split a CARD_AWAKE=turns run's frame lines into keep-awake ON vs OFF: py awake_split.py runNN
import re, sys, statistics as S
A = re.compile(r'\x1b\[[0-9;]*m')
F = re.compile(r'(\d\d):(\d\d):(\d\d\.\d+)Z\s+INFO victory_gpu::host: (\d+\.\d+) fps, (\d+\.\d+) ms/frame \(([\d.]+) preparing.*?; ([\d.]+) on the GPU; ([\d.]+) copying back.*?\), (\d+) draws')
T = re.compile(r'(\d\d):(\d\d):(\d\d\.\d+)Z.*kept awake, by turns.*?on\S*=\S*(true|false)')
sec = lambda m: int(m[1]) * 3600 + int(m[2]) * 60 + float(m[3])
state, rows = None, {True: [], False: []}
for line in open(r'@WORK@\victory-cache\logs\%s.err' % sys.argv[1], encoding='utf-8', errors='replace'):
    line = A.sub('', line)
    m = T.search(line)
    if m: state = m[4] == 'true'; switched = sec(m); continue
    m = F.search(line)
    if m and state is not None and 4000 <= int(m[9]) <= 7500 and sec(m) - switched > 2:  # skip 2s after a switch
        rows[state].append([float(m[i]) for i in (4, 5, 6, 7, 8)] + [int(m[9])])
for st, r in rows.items():
    if r:
        md = lambda i: round(S.median(x[i] for x in r), 1)
        print('keep-awake %-3s n=%2d fps %s ms %s prep %s gpu-wait %s copyback %s draws %s' % ('ON' if st else 'OFF', len(r), md(0), md(1), md(2), md(3), md(4), md(5)))
