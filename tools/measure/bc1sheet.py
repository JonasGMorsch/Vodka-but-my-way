"""BC1 bake results (guest12 / R331 `*.bc` raw blocks of 128x128 f71/f72 copy destinations): every DISTINCT
content (by hash) with the frames/resources it was seen at, and contact sheets of them (full 128x128, 8 per row),
stdlib only (zlib PNG writer).

usage: py -I bc1sheet.py <capture_dir> <out_prefix> [--last]   (--last: only each resource's last content)
"""
import os, re, sys, zlib, struct, hashlib, collections

cap, out = sys.argv[1], sys.argv[2]
NAME = re.compile(r'frame-(\d+)-(\d+)-(0x[0-9a-f]+)-(\d+)x(\d+)-f(7[0-8])\.bc$')


def bc1(data, w=128, h=128, bc3=False):
    px = bytearray(w * h * 3)
    bw = w // 4
    step = 16 if bc3 else 8
    for b in range(len(data) // step):
        bx, by = b % bw, b // bw
        base = b * step + (8 if bc3 else 0)
        c0, c1, bits = struct.unpack_from('<HHI', data, base)
        alpha = [255] * 16
        if bc3:
            a0, a1 = data[b * step], data[b * step + 1]
            ab = int.from_bytes(data[b * step + 2:b * step + 8], 'little')
            if a0 > a1:
                ap = [a0, a1] + [((6 - i) * a0 + (i + 1) * a1) // 7 for i in range(6)]
            else:
                ap = [a0, a1] + [((4 - i) * a0 + (i + 1) * a1) // 5 for i in range(4)] + [0, 255]
            alpha = [ap[(ab >> (3 * p)) & 7] for p in range(16)]
        rgb = lambda c: (((c >> 11) & 31) * 255 // 31, ((c >> 5) & 63) * 255 // 63, (c & 31) * 255 // 31)
        a, z = rgb(c0), rgb(c1)
        if c0 > c1 or bc3:
            pal = [a, z, tuple((2 * a[i] + z[i]) // 3 for i in range(3)), tuple((a[i] + 2 * z[i]) // 3 for i in range(3))]
        else:
            pal = [a, z, tuple((a[i] + z[i]) // 2 for i in range(3)), (255, 0, 255)]  # magenta = transparent
        for p in range(16):
            x, y = bx * 4 + p % 4, by * 4 + p // 4
            c = pal[(bits >> (2 * p)) & 3]
            al = alpha[p]
            bg = 96 if ((x // 8 + y // 8) & 1) else 160  # checker behind alpha
            px[(y * w + x) * 3:(y * w + x) * 3 + 3] = bytes((c[i] * al + bg * (255 - al)) // 255 for i in range(3))
    return px


def png(path, w, h, rgb):
    raw = b''.join(b'\0' + bytes(rgb[y * w * 3:(y + 1) * w * 3]) for y in range(h))
    chunk = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d) & 0xffffffff)
    open(path, 'wb').write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0))
                           + chunk(b'IDAT', zlib.compress(raw, 6)) + chunk(b'IEND', b''))


files = []
for f in os.listdir(cap):
    m = NAME.match(f)
    if m:
        files.append((int(m.group(1)), m.group(3) + '-' + m.group(4) + 'x' + m.group(5), f + '|' + m.group(6) + '|' + m.group(4) + '|' + m.group(5)))
files.sort()
if '--last' in sys.argv:
    last = {}
    for fr, res, f in files:
        last[res] = (fr, res, f)
    files = sorted(last.values())
seen = collections.OrderedDict()
blank = 0
for fr, res, f in files:
    f, fmt, fw, fh = f.split('|')
    d = open(os.path.join(cap, f), 'rb').read()
    if len(set(d)) <= 1:
        blank += 1
        continue
    hsh = hashlib.sha1(d).hexdigest()[:12]
    if hsh not in seen:
        seen[hsh] = dict(data=d, frames=[], res=set(), bc3=int(fmt) >= 76, w=int(fw), h=int(fh))
    seen[hsh]['frames'].append(fr)
    seen[hsh]['res'].add(res)
print(f'{len(files)} .bc files, {blank} all-same-byte, {len(seen)} distinct contents')
items = list(seen.items())
with open(out + '_index.txt', 'w') as o:
    for i, (hsh, s) in enumerate(items):
        o.write(f'{i:4} {hsh} {s["w"]}x{s["h"]} {"bc3" if s["bc3"] else "bc1"} frames {s["frames"][0]}..{s["frames"][-1]} n{len(s["frames"])} res {len(s["res"])}\n')
cols, per = 8, 64
if '--pngs' in sys.argv:
    # every distinct content as its own full-size PNG: <out>_pngs/<idx>-<WxH>-<bc>-f<first frame>-<hash>.png
    d = out + '_pngs'
    os.makedirs(d, exist_ok=True)
    for i, (hsh, s) in enumerate(items):
        png(os.path.join(d, f"{i:04}-{s['w']}x{s['h']}-{'bc3' if s['bc3'] else 'bc1'}-f{s['frames'][0]}-{hsh}.png"), s['w'], s['h'],
            bc1(s['data'], s['w'], s['h'], bc3=s['bc3']))
    print('pngs in', d)
if '--size' in sys.argv:
    want = sys.argv[sys.argv.index('--size') + 1]
    items = [it for it in items if f"{it[1]['w']}x{it[1]['h']}" == want]
for start in range(0, len(items), per):
    part = items[start:start + per]
    rows = (len(part) + cols - 1) // cols
    W, H = cols * 130, rows * 130
    sheet = bytearray(W * H * 3)
    for i, (hsh, s) in enumerate(part):
        w, h = s['w'], s['h']
        img = bc1(s['data'], w, h, bc3=s['bc3'])
        k = max(1, w // 128)
        ox, oy = (i % cols) * 130, (i // cols) * 130
        for y in range(min(128, h // k)):
            for x in range(min(128, w // k)):
                o = ((oy + y) * W + ox + x) * 3
                q = ((y * k) * w + x * k) * 3
                sheet[o:o + 3] = img[q:q + 3]
    p = f'{out}_{start // per}.png'
    png(p, W, H, sheet)
    print('sheet', p, f'items {start}..{start + len(part) - 1}')
