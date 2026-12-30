"""Bake-atlas dumps (guest10 / R330): per atlas resource, its LAST dumped picture (the final bake result) and
the frames it was drawn in; a contact sheet of those last pictures (scaled) per capture.

usage: py atlassheet.py <capture_dir> <out_prefix> [thumb=384]
Names: frame-<n>-<i>-<resource>-2048x2048-f<fmt>.png
"""
import os, re, sys, collections
from PIL import Image

cap, out = sys.argv[1], sys.argv[2]
th = int(sys.argv[3]) if len(sys.argv) > 3 else 384
NAME = re.compile(r'frame-(\d+)-(\d+)-(0x[0-9a-f]+)-2048x2048-f(\d+)\.png$')
by = collections.defaultdict(list)
for f in os.listdir(cap):
    m = NAME.match(f)
    if m:
        by[(m.group(3), m.group(4))].append((int(m.group(1)), f))
rows = []
for (res, fmt), lst in sorted(by.items(), key=lambda kv: max(x[0] for x in kv[1])):
    lst.sort()
    frames = [x[0] for x in lst]
    rows.append((res, fmt, frames, lst[-1][1]))
    print(f'{res} f{fmt}: {len(frames)} frames, {frames[0]}..{frames[-1]}  last={lst[-1][1]}')
cols = 4
for start in range(0, len(rows), 16):
    part = rows[start:start + 16]
    sheet = Image.new('RGB', (cols * th, ((len(part) + cols - 1) // cols) * (th + 14)), (40, 40, 40))
    for i, (res, fmt, frames, name) in enumerate(part):
        im = Image.open(os.path.join(cap, name)).convert('RGB').resize((th, th))
        x, y = (i % cols) * th, (i // cols) * (th + 14)
        sheet.paste(im, (x, y + 14))
        try:
            from PIL import ImageDraw
            ImageDraw.Draw(sheet).text((x + 2, y), f'{res[-6:]} f{fmt} n{len(frames)} last{frames[-1]}', fill=(255, 255, 0))
        except Exception:
            pass
    p = f'{out}_{start // 16}.png'
    sheet.save(p)
    print('sheet', p)
