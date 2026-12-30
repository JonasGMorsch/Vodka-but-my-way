"""Per logical CPU: share of samples in one process; and its context switches in / per second, from an xperf dumper text.
usage: py -I xperf_percore_cs.py <dump> <process.exe>"""
import sys, collections
path, proc = sys.argv[1], sys.argv[2].lower() + ' ('
per = collections.Counter(); allcpu = collections.Counter(); t0 = t1 = None; cs_in = 0; hdr = {}
with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if s.startswith('SampledProfile,'):
            p = [x.strip() for x in s.split(',')]
            if len(p) < 8 or not p[1].isdigit():
                continue
            ts = int(p[1]); t0 = ts if t0 is None else t0; t1 = ts
            cpu = int(p[5]); allcpu[cpu] += 1
            if proc in p[2].lower():
                per[cpu] += 1
        elif s.startswith('CSwitch,'):
            p = [x.strip() for x in s.split(',')]
            if 'CSwitch' not in hdr and not p[1].isdigit():
                hdr['CSwitch'] = p; continue
            if len(p) > 3 and proc in p[2].lower():
                cs_in += 1
span = (t1 - t0) / 1e6
shares = [per[c] / allcpu[c] if allcpu[c] else 0 for c in sorted(allcpu)]
busy = sorted(shares, reverse=True)
print(f'{span:.1f} s, {len(allcpu)} CPUs; process cores {sum(per.values())/span/1000:.2f}; '
      f'per-CPU share: max {busy[0]*100:.0f}%, top-6 mean {sum(busy[:6])/6*100:.0f}%, median {busy[len(busy)//2]*100:.0f}%, '
      f'CPUs over 50% {sum(1 for b in busy if b > .5)}; switches into it {cs_in/span:.0f}/s')
