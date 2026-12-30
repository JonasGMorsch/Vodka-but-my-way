"""Medians of per-second stats lines over a run (skipping the first N seconds), for comparing runs.
usage: py -I run_compare.py <log> [skip_s=120] [label]"""
import sys, re, statistics as st
path = sys.argv[1]; skip = float(sys.argv[2]) if len(sys.argv) > 2 else 120
pats = {
    'frame p50 ms': (r'frame pacing: n=\d+ p50=([\d.]+)ms', 1),
    'fps (n/s)': (r'frame pacing: n=(\d+) ', 1),
    'copies ms/frame': (r'frame detail: copies ([\d.]+)ms', 1),
    'copies MB/frame': (r'frame detail: copies [\d.]+ms ([\d.]+)MB', 1),
    'windows copy MB': (r'windows outside buffers ([\d.]+) MB', 1),
    'windows copy ms': (r'windows outside buffers [\d.]+ MB ([\d.]+) ms', 1),
    'card nothing queued ms': (r"the card's clock per frame: nothing of ours queued ([\d.]+) ms", 1),
    'submit thread worked ms': (r'that thread worked ([\d.]+) ms', 1),
    'line stood at untranslated ms': (r'([\d.]+) ms at lists not yet translated', 1),
    'thin all-threads ms': (r'translated by threads of ours per frame \(VICTORY_THIN\): \d+ in ([\d.]+) ms', 1),
    'longest list ms': (r'the longest list since the last line ([\d.]+) ms', 1),
    'twin sync ms': (r'twin of the title.s graphics heap .*?, ([\d.]+) ms \(', 1),
    'twin write-watch ms': (r'twin of the title.s graphics heap .*?\(([\d.]+) ms asking', 1),
    'twin MB': (r'parts of 4 KiB copied \(([\d.]+) MB\)', 1),
    'filter written MB': (r'VICTORY_COPY_FILTER\): [\d.]+ MB inspected, [\d.]+ MB skipped unchanged, ([\d.]+) MB written', 1),
    'filter inspected MB': (r'VICTORY_COPY_FILTER\): ([\d.]+) MB inspected', 1),
    'title frames/s': (r'([\d.]+) title frames/s', 1),
}
vals = {k: [] for k in pats}; t0 = None
def secs(ts):
    h, m, s = ts.split(':'); return int(h) * 3600 + int(m) * 60 + float(s)
with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        ts = line[:12]
        if not re.match(r'\d\d:\d\d:\d\d', ts): continue
        t = secs(ts); t0 = t if t0 is None else t0
        if t - t0 < skip: continue
        for k, (p, g) in pats.items():
            m = re.search(p, line)
            if m: vals[k].append(float(m.group(g)))
print(f'== {sys.argv[3] if len(sys.argv) > 3 else path}')
for k, v in vals.items():
    if v: print(f'  {k:32} median {st.median(v):8.2f}   p10 {sorted(v)[len(v)//10]:8.2f}   p90 {sorted(v)[len(v)*9//10]:8.2f}   n={len(v)}')
