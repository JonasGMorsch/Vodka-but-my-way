"""Pull the decoration-bake draws' slot lines out of a guest capture folder into one small file,
in the shape of ours (VICTORY_BAKE_LIST): '<frame> <draw> names [...] ~slot ...' per slot.
Skips ops files already done (appends), so it can run again while the capture grows.

usage: py bakeextract.py <capture_dir> <out.txt>
"""
import os, re, sys, glob

BAKE = ('c0a7fe77b1862e10', '0d1575a396dfe513', 'b7cfd8dda91ebb6b', '280967ad158cee0b',
        'fa455c8a3c32577b', 'd126bcae5d5d8d26', 'fcee612943c008e0')
cap, out = sys.argv[1], sys.argv[2]
done_path = out + '.done'
done = set(open(done_path).read().split()) if os.path.exists(done_path) else set()
files = sorted(glob.glob(os.path.join(cap, 'frame-*-ops.txt')),
               key=lambda p: int(re.search(r'frame-(\d+)-ops', p).group(1)))
newest = files[-1] if files else None  # may still be written
n_new = bakes = 0
with open(out, 'a', encoding='utf-8') as o, open(done_path, 'a') as d:
    for p in files:
        name = os.path.basename(p)
        if name in done or p == newest:
            continue
        frame = re.search(r'frame-(\d+)-ops', p).group(1)
        head = None
        draw = -1
        with open(p, 'rb') as f:
            for raw in f:
                c = raw[:1]
                if c.isdigit():
                    draw += 1
                    line = raw.decode('utf-8', 'replace')
                    head = None
                    if any(h in line for h in BAKE):
                        bakes += 1
                        names = re.search(r'names \[[^\]]*\]', line)
                        head = f'{frame} {draw} {names.group(0) if names else "names [?]"}'
                    continue
                if head is not None and b'~slot' in raw:
                    o.write(head + '     ' + raw.decode('utf-8', 'replace').strip() + '\n')
        d.write(name + '\n')
        n_new += 1
print(f'{n_new} new ops files, {bakes} bake draws')
