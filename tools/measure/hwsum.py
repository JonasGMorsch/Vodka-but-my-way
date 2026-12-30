# hwsum.py RUN [RUN...]: hardware use by scene band (transit 20-3999 draws, prison 4000-7500).
# Joins logs/runNN.usage (local wall clock, 10-15 s samples: per-pid GPU engines, shared/dedicated GB)
# and logs/runNN.threads.csv (seconds since start, per-thread CPU %) to the frame lines of runNN.err (UTC).
import re, sys, datetime, statistics as st

LOG = '@WORK@/victory-cache/logs/'
ANSI = re.compile(r'\x1b\[[0-9;]*m')
FRAME = re.compile(r'^(\d{4}-\d\d-\d\dT(\d\d):(\d\d):(\d\d))\.\d+Z.*?([\d.]+) fps, [\d.]+ ms/frame .*?\) ?[, ] ?(\d+) draws')


def band(d):
    return 'transit' if 20 <= d < 4000 else 'prison' if 4000 <= d <= 7500 else None


def frames(run):
    out = []
    with open(LOG + f'run{run}.err', encoding='utf-8', errors='replace') as f:
        for line in f:
            if 'ms/frame' not in line:
                continue
            m = FRAME.search(ANSI.sub('', line))
            if m:
                s = int(m.group(2)) * 3600 + int(m.group(3)) * 60 + int(m.group(4))
                out.append((s, float(m.group(5)), int(m.group(6))))
    return out


def near(fr, s):
    best = min(fr, key=lambda x: abs(x[0] - s)) if fr else None
    return best if best and abs(best[0] - s) <= 8 else None


def main(run):
    fr = frames(run)
    if not fr:
        print(f'R{run}: no frame lines'); return
    # UTC offset of the box (usage is local): local = utc - 3 h here; found from the first sample pair.
    off = round((datetime.datetime.now().astimezone().utcoffset().total_seconds()))
    acc = {}
    pid = None
    try:
        lines = open(LOG + f'run{run}.usage', encoding='utf-8', errors='replace').read().splitlines()
    except OSError:
        lines = []
    for line in lines:
        m = re.match(r'(\d\d):(\d\d):(\d\d) \|(.*?)\| S=([\d.]+) D=([\d.]+)', line)
        if not m:
            continue
        s = (int(m.group(1)) * 3600 + int(m.group(2)) * 60 + int(m.group(3)) - off) % 86400
        f = near(fr, s)
        if not f or not band(f[2]):
            continue
        eng = re.findall(r'pid_(\d+)_\S+?_eng_(\d+) (\w+(?: \d)?) (\d+)', m.group(4))
        if pid is None:
            c = [p for p, e, n, v in eng if n.startswith('compute') and p != '4']
            pid = c[0] if c else None
        v = {'3d': 0, 'compute0': 0, 'copy_own': 0, 'copy_system': 0}
        for p, e, n, val in eng:
            val = int(val)
            if p == '4' and n == 'copy':
                v['copy_system'] += val
            elif p == pid and n == '3d':
                v['3d'] += val
            elif p == pid and n.startswith('compute'):
                v['compute0'] += val
            elif p == pid and n == 'copy':
                v['copy_own'] += val
        v['sharedGB'] = float(m.group(5)); v['dedicatedGB'] = float(m.group(6))
        for k, x in v.items():
            acc.setdefault(band(f[2]), {}).setdefault(k, []).append(x)
    # CPU: threads.csv seconds since start ~ first frame line time.
    cpu = {}
    try:
        t0 = fr[0][0] - 60
        per = {}
        for row in open(LOG + f'run{run}.threads.csv', encoding='utf-8', errors='replace').read().splitlines()[1:]:
            p = row.split(',')
            if len(p) >= 4 and p[2].startswith('_TOTAL'):
                per[float(p[0])] = float(p[3])
        for t, total in per.items():
            f = near(fr, int(t0 + t))
            if f and band(f[2]):
                cpu.setdefault(band(f[2]), []).append(total / 100)
    except OSError:
        pass
    for b in ('transit', 'prison'):
        fps = [x[1] for x in fr if band(x[2]) == b]
        if not fps:
            continue
        a = acc.get(b, {})
        g = lambda k: f"{st.mean(a[k]):.0f}" if a.get(k) else '-'
        gb = lambda k: f"{st.mean(a[k]):.1f}" if a.get(k) else '-'
        c = f"{st.median(cpu[b]):.1f}" if cpu.get(b) else '-'
        print(f"R{run} {b:7s} fps med {st.median(fps):5.1f} (n={len(fps)}) | GPU 3d {g('3d')}% compute0 {g('compute0')}% "
              f"copy own {g('copy_own')}% System-copy(paging) {g('copy_system')}% | VRAM {gb('dedicatedGB')} GB shared {gb('sharedGB')} GB | CPU cores busy {c}/36")


for r in sys.argv[1:]:
    main(r)
