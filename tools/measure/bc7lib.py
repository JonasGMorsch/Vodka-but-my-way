"""Minimal BC7 decoder (stdlib), RGB out (alpha over a checker). decode(data, w, h) -> bytearray w*h*3."""

P2 = [0xcccc,0x8888,0xeeee,0xecc8,0xc880,0xfeec,0xfec8,0xec80,0xc800,0xffec,0xfe80,0xe800,0xffe8,0xff00,0xfff0,0xf000,
      0xf710,0x008e,0x7100,0x08ce,0x008c,0x7310,0x3100,0x8cce,0x088c,0x3110,0x6666,0x366c,0x17e8,0x0ff0,0x718e,0x399c,
      0xaaaa,0xf0f0,0x5a5a,0x33cc,0x3c3c,0x55aa,0x9696,0xa55a,0x73ce,0x13c8,0x324c,0x3bdc,0x6996,0xc33c,0x9966,0x0660,
      0x0272,0x04e4,0x4e40,0x2720,0xc936,0x936c,0x39c6,0x639c,0x9336,0x9cc6,0x817e,0xe718,0xccf0,0x0fcc,0x7744,0xee22]
P3 = [0xaa685050,0x6a5a5040,0x5a5a4200,0x5450a0a8,0xa5a50000,0xa0a05050,0x5555a0a0,0x5a5a5050,0xaa550000,0xaa555500,
      0xaaaa5500,0x90909090,0x94949494,0xa4a4a4a4,0xa9a59450,0x2a0a4250,0xa5945040,0x0a425054,0xa5a5a500,0x55a0a0a0,
      0xa8a85454,0x6a6a4040,0xa4a45000,0x1a1a0500,0x0050a4a4,0xaaa59090,0x14696914,0x69691400,0xa08585a0,0xaa821414,
      0x50a4a450,0x6a5a0200,0xa9a58000,0x5090a0a8,0xa8a09050,0x24242424,0x00aa5500,0x24924924,0x24499224,0x50a50a50,
      0x500aa550,0xaaaa4444,0x66660000,0xa5a0a5a0,0x50a050a0,0x69286928,0x44aaaa44,0x66666600,0xaa444444,0x54a854a8,
      0x95809580,0x96969600,0xa85454a8,0x80959580,0xaa141414,0x96960000,0xaaaa1414,0xa05050a0,0xa0a5a5a0,0x96000000,
      0x40804080,0xa9a8a9a8,0xaaaaaa44,0x2a4a5254]
A2 = [15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,2,8,2,2,8,8,15,2,8,2,2,8,8,2,2,
      15,15,6,8,2,8,15,15,2,8,2,2,2,15,15,6,6,2,6,8,15,15,2,2,15,15,15,15,15,2,2,15]
A3a = [3,3,15,15,8,3,15,15,8,8,6,6,6,5,3,3,3,3,8,15,3,3,6,10,5,8,8,6,8,5,15,15,
       8,15,3,5,6,10,8,15,15,3,15,5,15,15,15,15,3,15,5,5,5,8,5,10,5,10,8,13,15,12,3,3]
A3b = [15,8,8,3,15,15,3,8,15,15,15,15,15,15,15,8,15,8,15,3,15,8,15,8,3,15,6,10,15,15,10,8,
       15,3,15,10,10,8,9,10,6,15,8,15,3,6,6,8,15,3,15,15,15,15,15,15,15,15,15,15,3,15,15,8]
W2 = [0,21,43,64]; W3 = [0,9,18,27,37,46,55,64]; W4 = [0,4,9,13,17,21,26,30,34,38,43,47,51,55,60,64]
WT = {2: W2, 3: W3, 4: W4}
# mode: subsets, partition bits, rotation bits, idxsel bits, color bits, alpha bits, endpoint P bits, shared P bits, index bits, index2 bits
MODES = [(3,4,0,0,4,0,1,0,3,0),(2,6,0,0,6,0,0,1,3,0),(3,6,0,0,5,0,0,0,2,0),(2,6,0,0,7,0,1,0,2,0),
         (1,0,2,1,5,6,0,0,2,3),(1,0,2,0,7,8,0,0,2,2),(1,0,0,0,7,7,1,0,4,0),(2,6,0,0,5,5,1,0,2,0)]


class Bits:
    def __init__(s, b): s.v = int.from_bytes(b, 'little'); s.p = 0
    def get(s, n):
        r = (s.v >> s.p) & ((1 << n) - 1); s.p += n; return r


def block(b):
    if b[0] == 0:
        return [(0, 0, 0, 0)] * 16
    m = (b[0] & -b[0]).bit_length() - 1
    ns, pb, rb, isb, cb, ab, epb, spb, ib, ib2 = MODES[m]
    r = Bits(b); r.get(m + 1)
    part = r.get(pb); rot = r.get(rb); isel = r.get(isb)
    ne = ns * 2
    col = [[r.get(cb) for _ in range(ne)] for _ in range(3)]
    alp = [r.get(ab) for _ in range(ne)] if ab else [255] * ne
    if epb:
        ps = [r.get(1) for _ in range(ne)]
    elif spb:
        ps = [p for p in (r.get(1) for _ in range(ns)) for _ in (0, 1)]
    else:
        ps = None
    def ext(v, bits, p):
        if p is not None:
            v = (v << 1) | p; bits += 1
        v <<= 8 - bits
        return v | (v >> bits)
    eps = []
    for e in range(ne):
        p = ps[e] if ps else None
        rgb = [ext(col[c][e], cb, p) for c in range(3)]
        a = ext(alp[e], ab, p) if ab else 255
        eps.append(rgb + [a])
    def subset(i):
        if ns == 1: return 0
        if ns == 2: return (P2[part] >> i) & 1
        return (P3[part] >> (2 * i)) & 3
    def anchor(i):
        if i == 0: return True
        if ns == 2: return i == A2[part]
        if ns == 3: return i in (A3a[part], A3b[part])
        return False
    idx = []
    for i in range(16):
        idx.append(r.get(ib - (1 if anchor(i) else 0)))
    idx2 = []
    if ib2:
        for i in range(16):
            idx2.append(r.get(ib2 - (1 if i == 0 else 0)))
    out = []
    for i in range(16):
        s = subset(i); e0, e1 = eps[2 * s], eps[2 * s + 1]
        if ib2:
            ci, ai, cbits, abits = (idx2[i], idx[i], ib2, ib) if isel else (idx[i], idx2[i], ib, ib2)
        else:
            ci = ai = idx[i]; cbits = abits = ib
        wc, wa = WT[cbits][ci], WT[abits][ai]
        px = [((64 - wc) * e0[c] + wc * e1[c] + 32) >> 6 for c in range(3)] + [((64 - wa) * e0[3] + wa * e1[3] + 32) >> 6]
        if rot:
            px[3], px[rot - 1] = px[rot - 1], px[3]
        out.append(tuple(px))
    return out


def decode(data, w, h):
    px = bytearray(w * h * 3); bw = w // 4
    for n in range(len(data) // 16):
        bx, by = n % bw, n // bw
        if by * 4 >= h: break
        for i, (R, G, B, A) in enumerate(block(data[n * 16:n * 16 + 16])):
            x, y = bx * 4 + i % 4, by * 4 + i // 4
            bg = 96 if ((x // 8 + y // 8) & 1) else 160
            o = (y * w + x) * 3
            px[o:o + 3] = bytes(((R * A + bg * (255 - A)) // 255, (G * A + bg * (255 - A)) // 255, (B * A + bg * (255 - A)) // 255))
    return px
