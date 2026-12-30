"""BC1 bake results (guest12 / R331 `*.bc` raw blocks of 128x128 f71/f72 copy destinations): every DISTINCT
content (by hash) with the frames/resources it was seen at, and contact sheets of them (full 128x128, 8 per row),
stdlib only (zlib PNG writer).

usage: py -I bc1sheet.py <capture_dir> <out_prefix> [--last]   (--last: only each resource's last content)
"""
import os, re, sys, zlib, struct, hashlib, collections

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


