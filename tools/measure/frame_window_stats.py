"""larp frame-line stats over a UTC window. usage: py -I frame_window_stats.py <log> <HH:MM:SS> <HH:MM:SS> <label>"""
import re, sys
path, t0, t1, label = sys.argv[1:5]
s = re.sub(r'\x1b\[[0-9;]*m', '', open(path, encoding='utf-8', errors='replace').read())
fps=[];prep=[];draws=[];med=[];p95=[];p99=[];lng=[]
for line in s.splitlines():
    t = line[11:19]
    if not (t0 <= t <= t1): continue
    m = re.search(r' ([0-9.]+) fps, [0-9.]+ ms/frame \(([0-9.]+) ms preparing.*?, ([0-9]+) draws/frame', line)
    if m: fps.append(float(m[1])); prep.append(float(m[2])); draws.append(int(m[3]))
    m = re.search(r'median ([0-9.]+), 95th percentile ([0-9.]+), 99th ([0-9.]+), longest ([0-9.]+);', line)
    if m: med.append(float(m[1])); p95.append(float(m[2])); p99.append(float(m[3])); lng.append(float(m[4]))
a = lambda v: sum(v)/len(v)
print(f"| {label} | {t0}-{t1} | {len(fps)} | {a(fps):.1f} ({min(fps):.1f}-{max(fps):.1f}) | {a(prep):.1f} | {a(draws):.0f} | {a(med):.1f} | {a(p95):.1f} | {a(p99):.1f} | {max(lng):.1f} |")
