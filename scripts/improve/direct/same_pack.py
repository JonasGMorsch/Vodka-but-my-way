#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Does this PC make the same shader files as ours? Compares a folder of make_pack.py with the fingerprints in `expected/<card>.json`. Those are hashes only, nothing of the game.

    python same_pack.py <folder> --card rdna2            compare
    python same_pack.py <folder> --card rdna2 --write    make the fingerprints (for us)

The programs are counted in 256 parts by the first two digits of their hash, so that one program more or less spoils one part and not all. A pack made from another
drive may have a few programs more or less; that is no fault."""
import argparse, glob, hashlib, json, os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))


def look(folder):
    parts = [hashlib.sha256() for _ in range(256)]; count = [0] * 256
    with open(os.path.join(folder, 'render.pack'), 'rb') as f:
        head = f.read(16)
        if head[:8] != b'HUSTLER2': sys.exit('render.pack is not a pack of this renderer')
        table = f.read(56 * struct.unpack_from('<I', head, 8)[0])
    rows = []
    for at in range(0, len(table), 56):
        r = table[at:at + 56]; key = struct.unpack_from('<Q', r)[0]
        rows.append((key, r[8], r[9], r[12:16] + r[24:52]))       # sizes, and the hashes of what it binds and of its code; not where it lies
    for key, stage, form, rest in sorted(rows): i = key >> 56; count[i] += 1; parts[i].update(struct.pack('<QBB', key, stage, form) + rest)
    swap = {os.path.basename(p): hashlib.sha256(open(p, 'rb').read()).hexdigest()[:16] for p in sorted(glob.glob(os.path.join(folder, 'wide-tiles', '*.*')))}
    return {'programs': len(rows), 'count': count, 'parts': [p.hexdigest()[:12] for p in parts], 'swap': swap}


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument('folder'); a.add_argument('--card', required=True, choices=('rdna2', 'rdna3', 'rdna4')); a.add_argument('--write', action='store_true'); a = a.parse_args()
    mine = look(a.folder); path = os.path.join(HERE, 'expected', a.card + '.json')
    if a.write:
        os.makedirs(os.path.dirname(path), exist_ok=True); json.dump(mine, open(path, 'w', newline='\n'), indent=0); print('written: %s, %d programs, %d files beside' % (path, mine['programs'], len(mine['swap']))); return
    if not os.path.exists(path): print('no fingerprints for %s yet' % a.card); return
    ours = json.load(open(path)); same = sum(x == y for x, y in zip(mine['parts'], ours['parts'])); other = [n for n in sorted({*mine['swap'], *ours['swap']}) if mine['swap'].get(n) != ours['swap'].get(n)]
    print('programs: %d here, %d in ours; %d of 256 parts are the same to the bit' % (mine['programs'], ours['programs'], same))
    print('programs beside the pack: ' + ('all %d the same to the bit' % len(ours['swap']) if not other else '%d of %d the same; not: %s' % (len(ours['swap']) - len(other), len(ours['swap']), ', '.join(other[:12]))))
    if same == 256 and not other: print('SAME: this is what our PC makes too.')
    elif same >= 200: print('NEARLY: a few programs more, less or different. Usual when the drive saw other places, or with another version of dxc (the programs beside the pack).')
    else: print('NOT THE SAME: another state of the source, another build of the game, or other options. It may work all the same, but it is not what our PC makes.')


if __name__ == '__main__': main()
