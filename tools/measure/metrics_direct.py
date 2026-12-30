import csv, json, re, sys, statistics as st
from pathlib import Path
from collections import Counter
from datetime import datetime, timezone

B = Path(r'@WORK@\GTA6\PrivateBuildV6')

def parse_run(run, label=None, ohm_label=None):
    d = B / 'benchmarks' / run
    ev = [json.loads(l) for l in open(d / 'scenario.jsonl', encoding='utf-8') if l.strip()]
    ph = {x['name']: x['qpc_ticks'] for x in ev if x['event'] in ('phase', 'checkpoint', 'finish')}
    hz = int(ev[0]['qpc_hz'])
    b, e = ph['flight'], ph['flyover']
    rows = list(csv.DictReader(open(d / 'presents.csv', encoding='utf-8')))
    main = Counter(r['swap_chain'] for r in rows if b <= int(r['qpc_ticks']) < e).most_common(1)[0][0]
    q = [int(r['qpc_ticks']) for r in rows if r['swap_chain'] == main and b <= int(r['qpc_ticks']) < e]
    iv = [(q[i+1] - q[i]) * 1000.0 / hz for i in range(len(q) - 1)]
    real = [iv[i] + iv[i+1] for i in range(0, len(iv) - 1, 2)]
    desc = sorted(real, reverse=True)
    low = lambda frac: 1000 * max(1, int(len(desc) * frac)) / sum(desc[:max(1, int(len(desc) * frac))])
    out = dict(label=label or run, run=run, fps=1000 * len(real) / sum(real), low1=low(.01), low01=low(.001),
               p50=sorted(real)[len(real)//2], p95=sorted(real)[int(len(real)*.95)], p99=sorted(real)[int(len(real)*.99)], max=desc[0],
               gt334=sum(x > 33.4 for x in real), gt50=sum(x > 50 for x in real), gt100=sum(x > 100 for x in real), nframes=len(real), dur=(e-b)/hz)
    # CPU counters during flight
    cpu = B / 'logs' / f'cpu-{label}.csv'
    if cpu.exists():
        L = [l.strip() for l in open(cpu, encoding='utf-8-sig')]
        h = L[0].split(',')
        rs = [dict(zip(h, map(float, x[:len(h)]))) for x in (l.split(',') for l in L[1:] if l and not l.startswith('#'))]
        def val(t):
            for a, c in zip(rs, rs[1:]):
                if a['qpc'] <= t <= c['qpc']:
                    f = (t - a['qpc']) / (c['qpc'] - a['qpc'])
                    return a['game_cpu_100ns'] + f * (c['game_cpu_100ns'] - a['game_cpu_100ns'])
            return None
        vb, ve = val(b), val(e)
        if vb is not None and ve is not None:
            sec = (ve - vb) / 1e7
            out['cpu_ms'] = 1000 * sec / len(real)
            out['cpu_load_calc'] = round(100 * sec / out['dur'] / 36, 1)
    # OHM during flight
    ohm = B / 'logs' / f'ohm-{label}.csv'
    if ohm.exists():
        # last log timestamp -> flight end approx
        ls = (d / 'victory.log').read_text(encoding='utf-8', errors='replace').splitlines()
        ts = None
        for l in reversed(ls):
            m = re.match(r'(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?)Z', l)
            if m:
                ts = datetime.fromisoformat(m.group(1)).replace(tzinfo=timezone.utc).timestamp()
                break
        end = ts - 1.0
        start = end - (e - b) / hz
        R = list(csv.reader(open(ohm, encoding='utf-8-sig', errors='replace')))
        h = R[0]
        rows2 = [r for r in R[1:] if r and r[0].replace('.', '', 1).isdigit() and start <= float(r[0]) <= end]
        def med(sub):
            idx = [k for k, x in enumerate(h) if sub in x]
            vs = []
            for k in idx:
                for r in rows2:
                    try: vs.append(float(r[k]))
                    except Exception: pass
            return round(st.median(vs), 1) if vs else None
        out.update(ohm_rows=len(rows2), gpu_w=med('GPU Package|Power'), gpu_3d=med('D3D 3D|Load'), gpu_core=med('GPU Core|Load'),
                   gpu_mem=med('GPU Memory Used'), cpu_w=med('CPU Package|Power'), cpu_load=med('CPU Total|Load'), busiest=med('CPU Core Max|Load'))
    return out

if __name__ == '__main__':
    pairs = [a.split('=', 1) for a in sys.argv[1:]]
    for label, run in pairs:
        r = parse_run(run, label)
        print(f"{r['label']:12s} fps={r['fps']:5.2f} 1%={r['low1']:5.2f} 0.1%={r['low01']:5.2f} p50={r['p50']:5.2f} p95={r['p95']:5.2f} p99={r['p99']:5.2f} max={r['max']:5.1f} >33.4={r['gt334']} >50={r['gt50']} >100={r['gt100']} frames={r['nframes']} "
              f"CPU={r.get('cpu_ms')}ms CPUW={r.get('cpu_w')} load={r.get('cpu_load')}% maxCore={r.get('busiest')}% GPUW={r.get('gpu_w')} 3D={r.get('gpu_3d')}% core={r.get('gpu_core')}% mem={r.get('gpu_mem')}MB ohmRows={r.get('ohm_rows')} run={r['run']}")
