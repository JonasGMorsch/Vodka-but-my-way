"""Pixel-shader draw counts per capture: which shaders draw in A but not (or much less) in B/C.

usage: py pixdiff.py <ops_a> <ops_b> [<ops_c>] [labels...]
Draw lines start with a digit; the pixel hash is the 16 hex after 'pixel '.
"""
import re, sys, collections

PIX = re.compile(r'pixel ([0-9a-f]{16})')


def scan(path):
    c = collections.Counter()
    with open(path, encoding='utf-8', errors='replace') as f:
        for line in f:
            if line[:1].isdigit():
                m = PIX.search(line)
                c[m.group(1) if m else '-'] += 1
    return c


files = [a for a in sys.argv[1:] if a.endswith('.txt')]
labels = [a for a in sys.argv[1:] if not a.endswith('.txt')] or [f'F{i}' for i in range(len(files))]
cs = [scan(f) for f in files]
print('draws:', ', '.join(f'{l} {sum(c.values())}' for l, c in zip(labels, cs)))
a = cs[0]
rows = []
for h, n in a.items():
    others = [c.get(h, 0) for c in cs[1:]]
    if any(o == 0 for o in others):
        rows.append((h, n, others))
rows.sort(key=lambda r: -r[1])
print(f'shaders drawing in {labels[0]} but absent in another ({len(rows)}):')
for h, n, o in rows[:60]:
    print(f'  {h} {labels[0]}={n} ' + ' '.join(f'{l}={x}' for l, x in zip(labels[1:], o)))
