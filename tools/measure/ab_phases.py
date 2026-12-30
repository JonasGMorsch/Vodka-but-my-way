"""Summarize VICTORY_AB phase lines of a run, per scene band: PRISON (4000-7500 draws) and TRANSIT (20-3999 draws).
Transit matters as much as prison (user 12/02): a switch that wins prison but loses transit is NOT a win.
Usage: py ab_phases.py 287            (both bands)
       py ab_phases.py 287 4000 7500  (custom draw range)"""
import re, sys, statistics as st, collections
run = sys.argv[1]
rows = []
for l in open(rf'@WORK@\victory-cache\logs\run{run}.err', encoding='utf-8', errors='replace'):
    l = re.sub(r'\x1b\[[0-9;]*m', '', l)
    m = re.search(r'A/B phase (\d+) bits (\d+) on \[(.*?)\]: (\d+) frames, mean ([\d.]+) ms, median ([\d.]+), p90 ([\d.]+), (\d+) draws a frame, card busy ([\d.]+)', l)
    if m:
        rows.append(dict(n=int(m[1]), bits=int(m[2]), on=m[3] or '(none)', frames=int(m[4]), mean=float(m[5]), med=float(m[6]), p90=float(m[7]), draws=float(m[8]), busy=float(m[9])))

def band(name, lo, hi, minframes):
    use = [r for r in rows if lo <= r['draws'] <= hi and r['frames'] >= minframes]
    print(f'run{run} {name} ({lo:.0f}-{hi:.0f} draws): {len(use)} of {len(rows)} phases')
    g = collections.defaultdict(list)
    for r in use: g[r['on']].append(r)
    for on, rs in sorted(g.items()):
        ms = [r['mean'] for r in rs]
        print(f'  [{on}] n={len(rs)}  frame {st.median(ms):.2f} ms ({1000/st.median(ms):.1f} fps)  p90 {st.median([r["p90"] for r in rs]):.2f}  worst-phase p90 {max(r["p90"] for r in rs):.1f}  draws {st.median([r["draws"] for r in rs]):.0f}  busy {st.median([r["busy"] for r in rs]):.2f}  spread {min(ms):.1f}-{max(ms):.1f}')
    if len(g) == 2:
        keys = sorted(g)
        diffs, p90s = [], []
        for a, b in zip(use, use[1:]):
            if b['n'] == a['n'] + 1 and a['on'] != b['on']:
                x, y = (a, b) if a['on'] == keys[0] else (b, a)
                diffs.append(y['mean'] - x['mean']); p90s.append(y['p90'] - x['p90'])
        if diffs:
            print(f'  paired: [{keys[1]}] minus [{keys[0]}] = {st.median(diffs):+.2f} ms median over {len(diffs)} pairs (mean {st.mean(diffs):+.2f}, sd {st.pstdev(diffs):.2f}); p90 {st.median(p90s):+.2f} ms')

if len(sys.argv) > 2:
    band('custom', float(sys.argv[2]), float(sys.argv[3]) if len(sys.argv) > 3 else 1e9, 20)
else:
    band('PRISON', 4000, 7500, 20)
    band('TRANSIT', 20, 3999, 5)
