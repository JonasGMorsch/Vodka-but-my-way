"""#2289 A/B on larp-2289a: fps from the log's 5 s lines and title frame times from the DXGI present traces,
over each run's standing window. usage: py ab2289_frames.py
Frame generation 2x: the busiest present thread of the game's process shows 2 pictures per title frame, so
a title frame time is t[i+2]-t[i]. Times in local wall clock; the trace's zero is its file name's time."""
import re, statistics as st, subprocess, os, datetime as dt
X = r'C:\Program Files (x86)\Windows Kits\10\Windows Performance Toolkit\xperf.exe'
XD = r'@WORK@\victory-cache\xperf'
LD = r'@WORK@\runners\Larp-amd124\logs'
day = '2026-12-08'
# name, patch, etl stamp, pid, log, stand from, stand to, trace window to leave out
RUNS = [
    ('1 OFF', 0, '20261208-150329', 21868, 'play-2289a-4k-defer0-patch0-1-OFF-game-150329.log', '15:04:26', '15:09:02', None),
    ('2 ON', 1, '20261208-150932', 27080, None, '15:10:42', '15:16:53', ('15:14:00', '15:14:35')),
    ('3 ON', 1, '20261208-151710', None, None, '15:18:18', '15:24:45', ('15:21:36', '15:22:10')),
    ('4 OFF', 0, '20261208-152502', None, None, '15:26:18', '15:32:29', ('15:29:36', '15:30:10')),
]


def t(s):
    return dt.datetime.fromisoformat(f'{day}T{s}')


def log_for(name, patch):
    if name.startswith('1'):
        return os.path.join(LD, RUNS[0][4])
    n = name.split()[0]
    for f in os.listdir(LD):
        if f.startswith(f'play-2289a-4k-defer0-patch{patch}-{n}-') and f.endswith('.log'):
            return os.path.join(LD, f)


def lines(path, a, b, skip):
    out = []
    for l in open(path, encoding='utf-8', errors='replace'):
        l = re.sub(r'\x1b\[[0-9;]*m', '', l)
        m = re.match(r'(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)\.\d+Z.*?([\d.]+) fps, ([\d.]+) ms/frame \(([\d.]+) ms preparing.*?(\d+) draws/frame', l)
        if not m:
            continue
        w = dt.datetime.fromisoformat(m[1]) - dt.timedelta(hours=3)  # UTC-3 local
        if a <= w <= b and not (skip and t(skip[0]) <= w <= t(skip[1]) + dt.timedelta(seconds=5)):
            out.append((float(m[2]), float(m[3]), float(m[4]), int(m[5])))
    return out


def presents(stamp, pid, a, b, skip):
    etl = os.path.join(XD, f'presents-larp-2289a-{stamp}.etl')
    txt = etl[:-4] + '.txt'
    if not os.path.exists(txt):
        subprocess.run([X, '-i', etl, '-o', txt, '-a', 'dumper'], capture_output=True)
    zero = dt.datetime.strptime(stamp, '%Y%m%d-%H%M%S')
    by = {}
    for l in open(txt, encoding='utf-8', errors='replace'):
        if not l.startswith('Microsoft-Windows-DXGI/Present/win:Start,'):
            continue
        m = re.match(r'[^,]+,\s*(\d+),.*?\((\d+)\),\s*(\d+),', l)
        if not m:
            continue
        p = int(m[2])
        if pid and p != pid:
            continue
        by.setdefault((p, m[3]), []).append(int(m[1]) / 1e6)
    key = max(by, key=lambda k: len(by[k]))
    ts = [zero + dt.timedelta(seconds=s) for s in by[key]]
    ts = [x for x in ts if a <= x <= b and not (skip and t(skip[0]) <= x <= t(skip[1]))]
    ft = [(ts[i + 2] - ts[i]).total_seconds() * 1000 for i in range(0, len(ts) - 2)
          if (ts[i + 2] - ts[i]).total_seconds() < 1.0]
    return key, ft


def pct(v, q):
    v = sorted(v)
    return v[min(len(v) - 1, int(q * len(v)))]


for name, patch, stamp, pid, _, a, b, skip in RUNS:
    if not a:
        print(f'{name}: not yet'); continue
    a, b = t(a), t(b)
    lg = lines(log_for(name, patch), a, b, skip)
    key, ft = presents(stamp, pid, a, b, skip)
    fps = st.mean(x[0] for x in lg)
    print(f'{name}: log {len(lg)} x 5 s: {fps:.2f} fps (5 s windows {min(x[0] for x in lg):.1f}-{max(x[0] for x in lg):.1f}), '
          f'preparing {st.median(x[2] for x in lg):.1f} ms, draws {st.median(x[3] for x in lg):.0f} | presents {key}: '
          f'{len(ft)} title frames, median {st.median(ft):.1f} p95 {pct(ft, .95):.1f} p99 {pct(ft, .99):.1f} max {max(ft):.1f} ms')
