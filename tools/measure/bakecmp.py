"""Decoration-bake SOURCE state at bake time: guest (capture ops files, LIST_SLOTS = bake pixel shaders)
vs ours (VICTORY_BAKE_LIST slot lines, e.g. run311_bakeslots.txt or grep of a runNN.err).

usage: py bakecmp.py <guest_capture_dir> <ours_bakeslots.txt> [--all]
Per source texture (format + size + first4k of its memory), the first bake that read it:
mapped bytes, view levels, host kind, queue state. Summary counts first.
"""
import re, sys, os, glob, collections

BAKE = ('c0a7fe77b1862e10', '0d1575a396dfe513', 'b7cfd8dda91ebb6b', '280967ad158cee0b',
        'fa455c8a3c32577b', 'd126bcae5d5d8d26', 'fcee612943c008e0')
SLOT = re.compile(r'title=\[(placed texture|texture object|placed)[^\]]*?view_format=(\d+) (\d+x\d+) f\d+ levels=(\d+)'
                  r'.*?mapped=(\d+)/(\d+) first4k=(\w+) last4k=(\w+) view_levels=(\d+)\+(\d+)')
HOST = re.compile(r'host=\[([A-Za-z]+)')
QUEUE = re.compile(r'queue=\[([^\]]*)')


def parse_slot(line):
    m = SLOT.search(line)
    if not m:
        return None
    kind, vf, size, lv, mp, tot, f4, l4, v0, vn = m.groups()
    h = HOST.search(line)
    q = QUEUE.search(line)
    return dict(kind=kind, key=f'vf{vf} {size} L{lv} {f4}', mapped=int(mp), total=int(tot), last4k=l4,
                view=f'{v0}+{vn}', host=h.group(1) if h else '?', queue=(q.group(1) if q else '?')[:40])


def guest(folder):
    out = {}
    bakes = 0
    files = sorted(glob.glob(os.path.join(folder, 'frame-*-ops.txt')),
                   key=lambda p: int(re.search(r'frame-(\d+)-ops', p).group(1)))
    for p in files:
        frame = int(re.search(r'frame-(\d+)-ops', p).group(1))
        in_bake = False
        with open(p, encoding='utf-8', errors='replace') as f:
            for line in f:
                if line[:1].isdigit():
                    in_bake = any(h in line for h in BAKE)
                    bakes += in_bake
                    continue
                if in_bake and '~slot' in line:
                    s = parse_slot(line)
                    if s and s['key'] not in out:
                        s['frame'] = frame
                        out[s['key']] = s
    return bakes, len(files), out


def ours(path):
    out = {}
    draws = set()
    with open(path, encoding='utf-8', errors='replace') as f:
        for line in f:
            parts = line.split()
            if len(parts) < 2 or not parts[0].isdigit() or '~slot' not in line:
                continue
            draws.add((parts[0], parts[1]))
            s = parse_slot(line)
            if s and s['key'] not in out:
                s['frame'] = int(parts[0])
                out[s['key']] = s
    return len(draws), out


def summary(label, d):
    n = len(d)
    full = sum(1 for s in d.values() if s['mapped'] == s['total'])
    mip0 = sum(1 for s in d.values() if s['view'].startswith('0+'))
    queued = sum(1 for s in d.values() if s['queue'].startswith('queued'))
    hosts = collections.Counter(s['host'] for s in d.values())
    print(f'{label}: {n} distinct bake sources; fully mapped {full}; viewed from mip0 {mip0}; '
          f'queued (not uploaded yet) {queued}; host {dict(hosts)}')


def main():
    bakes, files, m = guest(sys.argv[1])
    od, o = ours(sys.argv[2])
    print(f'guest: {files} frames captured, {bakes} bake draws; ours: {od} bake draws')
    summary('guest', m)
    summary('ours ', o)
    keys = sorted(set(m) | set(o))
    print('\nsource                                   | guest: mapped view host queue | ours: same')
    for k in keys:
        a, b = m.get(k), o.get(k)
        fa = f"{a['mapped']}/{a['total']} {a['view']} {a['host']} {a['queue'][:22]}" if a else 'absent'
        fb = f"{b['mapped']}/{b['total']} {b['view']} {b['host']} {b['queue'][:22]}" if b else 'absent'
        if '--all' in sys.argv or fa.split()[:2] != fb.split()[:2]:
            print(f'{k:40} | {fa:58} | {fb}')


main()
