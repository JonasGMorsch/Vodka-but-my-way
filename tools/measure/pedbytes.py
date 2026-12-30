"""Ped-draw texture CONTENT across captures: by title memory address, the first4k/last4k hashes,
mapped bytes and view levels, side by side. Same address + different bytes = the title (or our
copy of it) holds different data there.

usage: py pedbytes.py <ops_a> <ops_b> [<ops_c>] [labels...]
"""
import re, sys, collections

PED = ('94d281151ca58b4f', 'a0f0a3c97bd2074d', 'b15ba4896d650511')
SLOT = re.compile(r'view_format=(\d+) (\d+)x(\d+) f\d+ levels=(\d+).*?memory=(0x[0-9a-f]+) mapped=(\d+)/(\d+) '
                  r'first4k=(\w+) last4k=(\w+) view_levels=(\d+\+\d+)')


def scan(path):
    out = {}
    in_ped = False
    with open(path, encoding='utf-8', errors='replace') as f:
        for line in f:
            if line[:1].isdigit():
                in_ped = any(h in line for h in PED) and 'pixel ' in line
                continue
            if not in_ped or '~slot' not in line:
                continue
            m = SLOT.search(line)
            if not m:
                continue
            vf, w, h, lv, mem, mp, tot, f4, l4, vl = m.groups()
            if int(w) < 256 or int(h) < 256:
                continue
            key = f'vf{vf} {w}x{h} L{lv}'
            out.setdefault((key, f4), (mem, f'{mp}/{tot}', l4, vl))
    return out


files = [a for a in sys.argv[1:] if a.endswith('.txt')]
labels = [a for a in sys.argv[1:] if not a.endswith('.txt')] or [f'F{i}' for i in range(len(files))]
scans = [scan(f) for f in files]
for l, s in zip(labels, scans):
    full = sum(1 for v in s.values() if v[1].split('/')[0] == v[1].split('/')[1])
    mip0 = sum(1 for v in s.values() if v[3].startswith('0+'))
    print(f'{l}: {len(s)} big ped textures, fully mapped {full}, viewed from mip0 {mip0}')
# textures (by first4k = content of the first page) seen in A: are they in the others, and alike?
a = scans[0]
same = diff = missing = 0
rows = []
for (key, f4), (mem, mp, l4, vl) in a.items():
    st = []
    for s in scans[1:]:
        v = s.get((key, f4))
        if v is None:
            st.append('absent')
        else:
            st.append(f'{v[1]} {v[3]} last4k={"same" if v[2] == l4 else "DIFF"}')
    rows.append((key, f4, mp, vl, st))
print(f'\n{labels[0]} texture (first4k) -> {", ".join(labels[1:])}')
for key, f4, mp, vl, st in sorted(rows):
    print(f'  {key:22} {f4} {mp:>15} {vl:5} | ' + ' | '.join(st))
