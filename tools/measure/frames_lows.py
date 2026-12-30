"""Frame log (LARP_FRAME_CSV) analysis: per segment of equal settings (fg_each x fg_no_spin, split where
either changes), the frame rate, 1% and 0.1% lows (fps of the mean of the slowest 1% / 0.1% intervals),
interval percentiles, the change from one frame to the next, and the copy queue per frame; then the
longest frames with what the copy queue did on them against a normal frame.
usage: py -I frames_lows.py <frames.csv> [longest=25] [skip_s=3]
  skip_s: seconds dropped after each change (the switch itself), and intervals over 1 s (loading, menus)
  are left out of the statistics and listed apart."""
import csv, sys, statistics as st

path = sys.argv[1]
top = int(sys.argv[2]) if len(sys.argv) > 2 else 25
skip = float(sys.argv[3]) if len(sys.argv) > 3 else 3.0
QPC = 10_000_000  # performance counter frequency on this machine (10 MHz)

rows = []
with open(path, newline='') as f:
    for r in csv.DictReader(f):
        rows.append({k: int(v) for k, v in r.items() if v != ''})
if not rows:
    sys.exit('empty frame log')
t0 = rows[0]['qpc']
has_copy = 'copy_bytes' in rows[0]
prev = None
for r in rows:
    r['t'] = (r['qpc'] - t0) / QPC
    r['ms'] = r['interval_us'] / 1000
    if has_copy:
        r['cmb'] = (r['copy_bytes'] - prev['copy_bytes']) / 1e6 if prev else 0.0
        r['cbeh'] = r['copy_behind'] - prev['copy_behind'] if prev else 0
        r['cunr'] = r['copy_unreached'] - prev['copy_unreached'] if prev else 0
    prev = r

# Segments of equal settings.
segs = []
for r in rows:
    key = (r['fg_each'], r['fg_no_spin'], r.get('live', 0))
    if not segs or segs[-1]['key'] != key:
        segs.append({'key': key, 'start': r['t'], 'rows': []})
    segs[-1]['rows'].append(r)


def pct(xs, p):
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(p / 100 * len(xs)))]


def low(xs, frac):
    xs = sorted(xs, reverse=True)
    n = max(1, int(len(xs) * frac))
    return 1000 / st.mean(xs[:n])


def stats(sel):
    ms = [r['ms'] for r in sel]
    steps = [abs(a['ms'] - b['ms']) for a, b in zip(sel, sel[1:])]
    out = (f"{len(ms):6d} fr  {1000 / st.mean(ms):5.1f} fps  1% {low(ms, .01):5.1f}  0.1% {low(ms, .001):5.1f}  "
           f"ms med {st.median(ms):5.1f} p95 {pct(ms, 95):5.1f} p99 {pct(ms, 99):5.1f} p99.9 {pct(ms, 99.9):6.1f} "
           f"max {max(ms):6.1f}  step p95 {pct(steps, 95) if steps else 0:5.1f}")
    if has_copy:
        out += (f"  copy/fr {st.mean(r['cmb'] for r in sel):5.2f} MB, behind {st.mean(r['cbeh'] for r in sel):4.2f}, "
                f"unreached {st.mean(r['cunr'] for r in sel):4.2f}")
    return out


print(f"{path}: {len(rows)} presents over {rows[-1]['t']:.0f} s; segments (fg_each, nospin, live generation), first {skip:g} s of each dropped,"
      " intervals over 1 s left out")
used = []
by_key = {}
for s in segs:
    sel = [r for r in s['rows'] if r['t'] >= s['start'] + skip and r['ms'] < 1000]
    hold = [r for r in s['rows'] if r['ms'] >= 1000]
    span = s['rows'][-1]['t'] - s['start']
    head = f"  t {s['start']:7.1f}-{s['rows'][-1]['t']:7.1f} s  fg {s['key'][0]} nospin {s['key'][1]} live {s['key'][2]}: "
    if len(sel) < 100:
        print(head + f"{len(sel)} frames: too few ({span:.0f} s)")
        continue
    print(head + stats(sel) + (f"  [{len(hold)} over 1 s]" if hold else ''))
    used += sel
    by_key.setdefault(s['key'], []).extend(sel)
print('by setting, all segments together:')
for k, sel in sorted(by_key.items()):
    print(f"  fg {k[0]} nospin {k[1]} live {k[2]}: " + stats(sel))

if used:
    med = st.median(r['ms'] for r in used)
    print(f"longest {top} frames (median {med:.1f} ms), with the frame before and after:")
    idx = {id(r): i for i, r in enumerate(rows)}
    for r in sorted(used, key=lambda r: -r['ms'])[:top]:
        i = idx[id(r)]
        b, a = rows[i - 1]['ms'] if i else 0, rows[i + 1]['ms'] if i + 1 < len(rows) else 0
        extra = ''
        if has_copy:
            extra = f"  copy {r['cmb']:6.2f} MB behind {r['cbeh']} unreached {r['cunr']}"
        print(f"  t {r['t']:8.2f} s  {b:6.1f} > {r['ms']:6.1f} > {a:6.1f} ms  draws {r['draws'] - rows[i - 1]['draws'] if i else 0:6d}"
              f"  fg {r['fg_each']} nospin {r['fg_no_spin']}{extra}")
    if has_copy:
        slow = [r for r in used if r['ms'] > 1.3 * med]
        norm = [r for r in used if r['ms'] <= med]
        for name, sel in (('frames over 1.3x median', slow), ('frames at or under median', norm)):
            if sel:
                print(f"  {name}: {len(sel)}, copy/fr {st.mean(r['cmb'] for r in sel):.2f} MB, behind "
                      f"{st.mean(r['cbeh'] for r in sel):.2f}, unreached {st.mean(r['cunr'] for r in sel):.2f}")
