"""Compare ped-draw texture slots between two capture ops files (guest LEONIDA_LIST_SLOTS / ours VICTORY_LIST_SLOTS).

usage: py pedslots.py <ops_a> <ops_b> [label_a label_b]
Per texture kind (view format, size, levels, title kind): how many ped-draw slot reads, and how the HOST side
looks (null / placed / object / other) in each capture. A kind whose host side is null or missing in one
capture but real in the other is the lead.
"""
import re, sys, collections

PED = ('94d281151ca58b4f', 'a0f0a3c97bd2074d', 'b15ba4896d650511')
KIND = re.compile(r'title=\[(texture object|placed texture|placed|Shader|null)[^\]]*?view_format=(\d+) (\d+x\d+) f(\d+) levels=(\d+)')
HOST = re.compile(r'host=\[([A-Za-z ]+)')
FLAGS = re.compile(r'(host_copy=\w+|staged=\w+|uploaded=\w+|dirty=\w+|title_fills=\w+)')


def scan(path):
    kinds = collections.Counter()
    hosts = collections.defaultdict(collections.Counter)
    flags = collections.defaultdict(collections.Counter)
    draws = 0
    in_ped = False
    with open(path, encoding='utf-8', errors='replace') as f:
        for line in f:
            if line[:1].isdigit():
                in_ped = any(h in line for h in PED) and ('pixel ' in line)
                if in_ped:
                    draws += 1
                continue
            if not in_ped or '~slot' not in line:
                continue
            m = KIND.search(line)
            if not m:
                continue
            key = f'{m.group(1)} vf{m.group(2)} {m.group(3)} f{m.group(4)} L{m.group(5)}'
            kinds[key] += 1
            h = HOST.search(line)
            hosts[key][h.group(1).strip() if h else '?'] += 1
            flags[key][' '.join(FLAGS.findall(line))] += 1
    return draws, kinds, hosts, flags


def main():
    a, b = sys.argv[1], sys.argv[2]
    la, lb = (sys.argv[3], sys.argv[4]) if len(sys.argv) > 4 else ('A', 'B')
    da, ka, ha, fa = scan(a)
    db, kb, hb, fb = scan(b)
    print(f'ped draws: {la} {da}, {lb} {db}')
    keys = sorted(set(ka) | set(kb), key=lambda k: -(ka[k] + kb[k]))
    print(f'{"kind":58} {la:>6} {lb:>6}  host {la} | host {lb}')
    for k in keys:
        hs_a = ','.join(f'{n}:{c}' for n, c in ha[k].most_common(3))
        hs_b = ','.join(f'{n}:{c}' for n, c in hb[k].most_common(3))
        print(f'{k:58} {ka[k]:6} {kb[k]:6}  {hs_a} | {hs_b}')
    print('\nflags of the top kinds:')
    for k in keys[:12]:
        print(' ', k)
        print('    ', la, fa[k].most_common(2))
        print('    ', lb, fb[k].most_common(2))


main()
