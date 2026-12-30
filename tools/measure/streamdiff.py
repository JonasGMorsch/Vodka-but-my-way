"""Which logged numbers separate fast-transit runs from slow ones.

py streamdiff.py FAST1,FAST2 SLOW1,SLOW2,... [--window transit|prison] [--top N]

For every log line type (module + text with numbers blanked), every numeric
field's median over the window is taken per run; fields are ranked by how
cleanly they separate the groups (gap between groups / spread inside them).
Event lines (no per-frame summary) are counted per second in the window.
"""
import re, sys, statistics as st, datetime as dt, collections

LOGS = r'@WORK@\victory-cache\logs'
NUM = re.compile(r'-?\d+(?:\.\d+)?')
HOST = re.compile(r'host: ([\d.]+) fps.*?(\d+) draws/frame')


def window(run, which):
    """(start, end) seconds of the transit window (world -> prison) or prison."""
    rows = []
    t0 = None
    for l in open(rf'{LOGS}\{run}.err', encoding='utf-8', errors='replace'):
        l = re.sub(r'\x1b\[[0-9;]*m', '', l)
        m = re.match(r'(\S+)Z ', l)
        if not m:
            continue
        t = dt.datetime.fromisoformat(m[1][:26])
        if t0 is None:
            t0 = t
        h = HOST.search(l)
        if h:
            rows.append(((t - t0).total_seconds(), int(h[2])))
    w0 = next((i for i, x in enumerate(rows) if x[1] >= 1000), None)
    p0 = next((i for i in range(w0, len(rows) - 2) if all(rows[j][1] >= 4000 for j in range(i, i + 3))), len(rows) - 1)
    if which == 'transit':
        return rows[w0][0], rows[p0][0]
    return rows[p0][0] + 30, rows[p0][0] + 150


def fields(run, lo, hi):
    """{key: [list of number-vectors]} for lines in [lo, hi) seconds."""
    out = collections.defaultdict(list)
    t0 = None
    for l in open(rf'{LOGS}\{run}.err', encoding='utf-8', errors='replace'):
        l = re.sub(r'\x1b\[[0-9;]*m', '', l)
        m = re.match(r'(\S+)Z\s+\w+ ([\w:]+): (.*)', l)
        if not m:
            continue
        t = dt.datetime.fromisoformat(m[1][:26])
        if t0 is None:
            t0 = t
        s = (t - t0).total_seconds()
        if not lo <= s < hi:
            continue
        text = m[3]
        # Addresses and hashes are not measures.
        text = re.sub(r'0x[0-9a-f]+', 'ADDR', text)
        key = m[2] + ' | ' + NUM.sub('#', text)[:160]
        out[key].append([float(x) for x in NUM.findall(text)])
    return out


def main():
    fast = sys.argv[1].split(',')
    slow = sys.argv[2].split(',')
    which = 'prison' if '--window' in sys.argv and sys.argv[sys.argv.index('--window') + 1] == 'prison' else 'transit'
    top = int(sys.argv[sys.argv.index('--top') + 1]) if '--top' in sys.argv else 40
    per = {}
    for r in fast + slow:
        lo, hi = window(r, which)
        per[r] = (fields(r, lo, hi), hi - lo)
        print(f'{r}: {which} window {lo:.0f}-{hi:.0f} s')
    keys = set.intersection(*[set(per[r][0]) for r in per]) | set.union(*[set(per[r][0]) for r in per])
    ranked = []
    for k in keys:
        # Event rate per second (every run, 0 where absent).
        rate = {r: len(per[r][0].get(k, [])) / max(per[r][1], 1) for r in per}
        f, s = [rate[r] for r in fast], [rate[r] for r in slow]
        if max(f + s) > 0.05:
            gap = min(f) - max(s) if min(f) > max(s) else (min(s) - max(f) if min(s) > max(f) else 0)
            if gap > 0:
                spread = (max(f) - min(f)) + (max(s) - min(s)) + 1e-9
                ranked.append((gap / spread, k, 'rate/s', f, s))
        # Fields of per-frame lines present in every run.
        if not all(k in per[r][0] for r in per):
            continue
        n = min(len(v) for r in per for v in per[r][0][k])
        if n == 0:
            continue
        for i in range(n):
            med = {r: st.median(v[i] for v in per[r][0][k] if len(v) > i) for r in per}
            f, s = [med[r] for r in fast], [med[r] for r in slow]
            if min(f) > max(s):
                gap = min(f) - max(s)
            elif min(s) > max(f):
                gap = min(s) - max(f)
            else:
                continue
            scale = max(abs(x) for x in f + s) + 1e-9
            if gap / scale < 0.1:
                continue
            spread = (max(f) - min(f)) + (max(s) - min(s)) + 1e-9
            ranked.append((gap / spread, k, f'field {i}', f, s))
    ranked.sort(key=lambda x: -x[0])
    for score, k, what, f, s in ranked[:top]:
        fmt = lambda xs: ' '.join(f'{x:.3g}' for x in xs)
        print(f'{score:7.2f}  {what:9s} fast [{fmt(f)}] slow [{fmt(s)}]  {k[:150]}')


main()
