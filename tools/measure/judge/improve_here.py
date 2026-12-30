"""Automated improvement loop: tries one change at a time on the same drive, keeps what helps, stacks it, goes on.
usage (from bin\\, in an administrator PowerShell, nothing else running):
    py -3 -I improve.py                 start, or go on where it stopped
    py -3 -I improve.py --status        what is kept, dropped and left; runs nothing
    py -3 -I improve.py --read <tag>    judge the runs of an ab_interleave.ps1 tag; runs nothing
options: --track fast-drive-short   --scale performance|quality   --pairs 3   --most 99 (candidates this session)

TARGET: 30 real fps all the time and no frame longer than 50 ms.
Each candidate in candidates.json is a set of LARP_* switches. It is driven against the kept set in the order
A B B A A B (A = kept, B = kept + candidate), so that warming up and drift hit both the same.
Kept if it is better by more than the runs differ among themselves, in this order:
  1. frames over 50 ms   2. share of time under 30 fps   3. real fps   4. the game's own CPU time a frame
and nothing before it in that order is clearly worse. "small" = better in every pair but within the noise: listed to
be tried together at the end, since small gains stack. State: improve-state.json, everything measured: improve-log.csv.
A kept switch is a speed result only: look at the picture (stills and motion) before it goes into play.ps1."""
import argparse, csv, json, os, re, statistics as st, subprocess, sys, time
HERE = '@WORK@/GTA6/PrivateBuildV6/bin'; ROOT = '@WORK@/GTA6/PrivateBuildV6'
STATE = os.path.join(HERE, 'improve-state.json'); LOG = os.path.join(HERE, 'improve-log.csv')
AB = os.path.join(ROOT, 'logs', 'ab-interleave.txt')
# name, column, +1 = more is better, least difference that counts
MEASURES = (('over50', 'frames over 50 ms', -1, 1.0), ('under30', '% of time under 30 fps', -1, 1.0),
            ('fps', 'real fps', 1, 0.2), ('cpu', 'CPU ms a frame', -1, 4.0))

def runs(tag):
    if not os.path.exists(AB): return
    text = open(AB, 'rb').read().replace(b'\0', b'').replace(b'\xff\xfe', b'').decode('utf-8', 'replace')
    for l in text.splitlines():
        m = re.match(r'(%s-\d+-(\w+)) exit=(\d+) run=(\S+)' % re.escape(tag), l)
        if m: yield m[1], m[2], int(m[3]), m[4]

def pace(tag):
    "what pace.py prints, as numbers, by run"
    out = subprocess.run([sys.executable, '-I', os.path.join(HERE, 'pace.py'), tag], capture_output=True, text=True).stdout
    got = {}
    for l in out.splitlines():
        p = [x.strip() for x in l.split('|')]
        if len(p) >= 6 and p[0].startswith(tag + '-'):
            r = p[4].replace('%', '').split(); c = p[5].split()
            got.setdefault(p[0], {}).update(fps=float(r[0]), p99=float(r[3]), max=float(r[4]), under30=float(r[5]), watts=float(c[0]), load=float(c[1]))
        m = re.match(r'(\S+)\s*\| game only:\s*([\d.]+) CPU', l)
        if m and m[1].startswith(tag + '-'): got.setdefault(m[1], {})['cpu'] = float(m[2])
        m = re.match(r'(\S+)\s*\| game only:.*busiest \S+ (\d+)%', l)
        if m and m[1] in got: got[m[1]]['busiest'] = float(m[2])
    return got

def over50(run):
    "game frames over 50 ms in the drive (the second present of a generated pair joined to its frame)"
    q = [int(r['qpc_ticks']) / 1e4 for r in csv.DictReader(open(os.path.join(ROOT, 'benchmarks', run, 'frames.csv'), encoding='utf-8'))]
    iv = [b - a for a, b in zip(q, q[1:])]
    e = {i for i in range(1, len(iv) - 1) if iv[i] < .6 * iv[i - 1] and iv[i] < .6 * iv[i + 1]}
    s = [x for i, x in enumerate(q) if i - 1 not in e] if len(e) > .35 * len(iv) else q
    return sum(b - a > 50 for a, b in zip(s, s[1:]))

def measured(tag):
    p = pace(tag); out = {}
    for label, cfg, code, run in runs(tag):
        d = p.get(label)
        if d and 'fps' in d: out.setdefault(cfg, []).append(dict(d, over50=over50(run), run=run, label=label))
    return out

def judge(a, b):
    "a: runs of the kept set, b: with the candidate -> verdict and why"
    if len(a) < 2 or len(b) < 2: return 'failed', 'fewer than two good runs on a side'
    better = small = None; why = []
    for key, name, sign, least in MEASURES:
        x, y = [r[key] for r in a if key in r], [r[key] for r in b if key in r]
        if len(x) < 2 or len(y) < 2: continue
        gain = sign * (st.mean(y) - st.mean(x)); noise = max(least, (st.stdev(x) + st.stdev(y)) / 2)
        why.append('%s %.1f -> %.1f' % (name, st.mean(x), st.mean(y)))
        if gain < -noise and not better: return 'worse', '; '.join(why)
        if gain > noise and not better: better = name
        if gain > 0 and min(sign * v for v in y) > max(sign * v for v in x): small = small or name
    return ('kept' if better else 'small' if small else 'no change'), '; '.join(why)

def drive(order, sets, tag, o):
    "puts the settings in ab_interleave.ps1's extra file and runs them"
    json.dump(sets, open(os.path.join(HERE, 'improve-sets.json'), 'w'), indent=1)
    return subprocess.run(['powershell', '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', os.path.join(HERE, 'ab_interleave.ps1'),
                           '-Order', ','.join(order), '-Track', o.track, '-Tag', tag, '-Scale', o.scale]).returncode

def env(*parts):
    d = {}
    for p in parts:
        for kv in filter(None, p.split(';')): k, v = kv.split('=', 1); d[k] = v
    return ';'.join('%s=%s' % x for x in d.items())

def on_target(rs): return rs and all(r['over50'] == 0 and r['under30'] < .5 for r in rs)

def show(s, cands):
    print('kept   :', s['kept'] or 'nothing yet')
    for v in ('kept', 'small', 'no change', 'worse', 'failed'):
        for n, r in s['done'].items():
            if r['verdict'] == v: print('%-9s %-28s %s' % (v, n, r['why']))
    print('to try :', ', '.join(c['name'] for c in cands if c['name'] not in s['done']) or 'none')

def main():
    ap = argparse.ArgumentParser(); ap.add_argument('--status', action='store_true'); ap.add_argument('--read')
    ap.add_argument('--track', default='fast-drive-short'); ap.add_argument('--scale', default='performance')
    ap.add_argument('--pairs', type=int, default=3); ap.add_argument('--most', type=int, default=99); o = ap.parse_args()
    if o.read:
        m = measured(o.read); names = list(m)
        for n in names:
            for r in m[n]: print('%-22s fps %.1f  under30 %.1f%%  over50 %d  max %.0f  CPU %.0f ms %s W load %s%% busiest %s%%' % (r['label'], r['fps'], r['under30'], r['over50'], r['max'], r.get('cpu', 0), r['watts'], r['load'], r.get('busiest', '?')))
        for n in names[1:]: print('%s against %s: %s (%s)' % ((n, names[0]) + judge(m[names[0]], m[n])))
        return
    cands = json.load(open(os.path.join(HERE, 'candidates.json'), encoding='utf-8'))
    s = json.load(open(STATE)) if os.path.exists(STATE) else {'kept': '', 'done': {}, 'n': 0}
    if o.status: return show(s, cands)
    left = [c for c in cands if c['name'] not in s['done']][:o.most]
    for c in left:
        s['n'] += 1; tag = 'im%d' % s['n']; order = [('A', 'B', 'B', 'A')[i % 4] for i in range(2 * o.pairs)]
        print('\n== %s: %s  (%s)' % (tag, c['name'], c['env']))
        json.dump(s, open(STATE, 'w'), indent=1)   # a tag is never used twice, even after a crash
        drive(['loop' + x for x in order], {'loopA': s['kept'], 'loopB': env(s['kept'], c['env'])}, tag, o)
        m = measured(tag); a, b = m.get('loopA', []), m.get('loopB', [])
        verdict, why = judge(a, b)
        if verdict == 'kept': s['kept'] = env(s['kept'], c['env'])
        s['done'][c['name']] = dict(verdict=verdict, why=why, env=c['env'], tag=tag, track=o.track, scale=o.scale)
        json.dump(s, open(STATE, 'w'), indent=1)
        new = not os.path.exists(LOG)
        with open(LOG, 'a', newline='', encoding='utf-8') as f:
            w = csv.writer(f)
            if new: w.writerow('time tag candidate side verdict run fps under30 over50 p99 max cpu_ms cpu_w cpu_load busiest'.split())
            for side, rs in (('kept', a), ('candidate', b)):
                for r in rs: w.writerow([time.strftime('%Y-%m-%d %H:%M'), tag, c['name'], side, verdict, r['run'], r['fps'], r['under30'], r['over50'], r['p99'], r['max'], r.get('cpu', ''), r['watts'], r['load'], r.get('busiest', '')])
        print('-> %s: %s' % (verdict, why))
        if not a and not b: sys.exit('no run gave results: look at logs\\ and benchmarks\\ before going on')
        if on_target(b if verdict == 'kept' else a): print('TARGET reached on %s. Confirm on the full fast-drive, then raise --scale.' % o.track); break
    show(s, cands)
main()
