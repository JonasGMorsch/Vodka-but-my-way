"""Decoration-bake sources (BC7 decoration textures etc.) at bake time, two bake-slot files compared
(ours: VICTORY_BAKE_LIST lines; guest: bakeextract.py output).

usage: py bakesrc.py <a_bakeslots.txt> <b_bakeslots.txt> [label_a label_b]
Counts slot READS by (format, size, view levels, mapped-full?, queue state, host), per file.
"""
import re, sys, collections

SLOT = re.compile(r'title=\[(placed texture|texture object|placed)[^\]]*?view_format=(\d+) (\d+x\d+) f\d+ levels=(\d+)'
                  r'.*?mapped=(\d+)/(\d+) first4k=(\w+) last4k=(\w+) view_levels=(\d+)\+(\d+)\] host=\[([A-Za-z]+)'
                  r'.*?queue=\[(\w+)')


def scan(path):
    c = collections.Counter()
    draws = set()
    with open(path, encoding='utf-8', errors='replace') as f:
        for line in f:
            p = line.split(None, 2)
            if len(p) < 3:
                continue
            m = SLOT.search(line)
            if not m:
                continue
            kind, vf, size, lv, mp, tot, f4, l4, v0, vn, host, q = m.groups()
            if vf not in ('98', '78', '71', '72', '83', '80', '77'):
                continue
            draws.add((p[0], p[1]))
            full = 'full' if mp == tot else f'{int(mp) * 100 // int(tot)}%'
            c[(f'vf{vf} {size} L{lv}', f'view {v0}+{vn}', full, q, host)] += 1
    return len(draws), c


a, b = sys.argv[1], sys.argv[2]
la, lb = (sys.argv[3], sys.argv[4]) if len(sys.argv) > 4 else ('A', 'B')
da, ca = scan(a)
db, cb = scan(b)
print(f'bake draws reading decoration textures: {la} {da}, {lb} {db}')
for lab, c in ((la, ca), (lb, cb)):
    tot = sum(c.values())
    mip0 = sum(n for k, n in c.items() if k[1].startswith('view 0+'))
    full = sum(n for k, n in c.items() if k[2] == 'full')
    queued = sum(n for k, n in c.items() if k[3] == 'queued')
    print(f'{lab}: {tot} reads; from mip0 {mip0} ({mip0 * 100 // max(tot, 1)}%); fully mapped {full} '
          f'({full * 100 // max(tot, 1)}%); queued (upload pending) {queued} ({queued * 100 // max(tot, 1)}%)')
for lab, c in ((la, ca), (lb, cb)):
    print(f'\n{lab} top kinds:')
    for k, n in c.most_common(18):
        print(f'  {n:5} ' + ' | '.join(k))
