"""Reader for VICTORY_MEM_DUMP snapshots (frame.rs mem_dump): "VMEM", then pieces of
base u64, length u64, type u32, protect u32, bytes. Title addresses (0x14xxxxxxx as in the
disassembly) are rebased with the title_base in the .txt next to the .bin.

    py memdump.py <file.bin> lights     # the light job's state at the snapshot
"""
import bisect
import struct
import sys


class Dump:
    def __init__(self, path):
        self.f = open(path, 'rb')
        assert self.f.read(4) == b'VMEM'
        self.starts, self.pieces = [], []
        pos = 4
        while True:
            head = self.f.read(24)
            if len(head) < 24:
                break
            base, n, _typ, _prot = struct.unpack('<QQII', head)
            self.starts.append(base)
            self.pieces.append((base, n, pos + 24))
            pos += 24 + n
            self.f.seek(pos)
        order = sorted(range(len(self.pieces)), key=lambda i: self.starts[i])
        self.pieces = [self.pieces[i] for i in order]
        self.starts = [self.starts[i] for i in order]
        txt = path[:-4] + '.txt'
        info = dict(l.split(None, 1) for l in open(txt).read().splitlines() if l.strip())
        self.base = int(info['title_base'], 16)
        self.frame = int(info['frame'])

    def read(self, at, n):
        i = bisect.bisect_right(self.starts, at) - 1
        if i < 0:
            return None
        base, size, off = self.pieces[i]
        if at + n > base + size:
            return None
        self.f.seek(off + at - base)
        return self.f.read(n)

    def img(self, va):
        return va - 0x140000000 + self.base

    def u8(self, a):
        b = self.read(a, 1)
        return b and b[0]

    def u16(self, a):
        b = self.read(a, 2)
        return b and struct.unpack('<H', b)[0]

    def u32(self, a):
        b = self.read(a, 4)
        return b and struct.unpack('<I', b)[0]

    def u64(self, a):
        b = self.read(a, 8)
        return b and struct.unpack('<Q', b)[0]

    def f32(self, a):
        b = self.read(a, 4)
        return struct.unpack('<f', b)[0] if b else float('nan')

    def vec(self, a, n=3):
        return [self.f32(a + 4 * k) for k in range(n)]


def lights(d):
    cam = d.vec(d.img(0x148982130))
    count = d.u32(d.img(0x148982224))
    recs = d.u64(d.img(0x148982228))
    listed = d.u32(d.img(0x148982244))
    lst = d.u64(d.img(0x148982248))
    cands = set(d.u32(lst + 4 * c) for c in range(min(listed or 0, 4096))) if lst else set()
    wanted = [d.u32(d.img(0x148d337c0 + 4 * i)) for i in range(16)]
    print(f'frame {d.frame} camera {cam} records {count} candidates {listed} wanted {wanted}')
    for r in range(min(count or 0, 8192)):
        rec = recs + r * 0x50
        lo, hi = d.vec(rec), d.vec(rec + 0x10)
        c = [(a + b) / 2 for a, b in zip(lo, hi)]
        dist = sum((x - y) ** 2 for x, y in zip(c, cam)) ** 0.5
        if not dist < 15:
            continue
        owner = d.u64(rec + 0x28)
        parts = d.u64(rec + 0x20)
        n = d.u16(parts + 0x78) if parts else 0
        boxes = d.u64(parts + 0x70) if parts else 0
        print(f' rec{r} {dist:.1f}m set{d.u8(rec + 0x44)} handle {d.u32(rec + 0x40) & 0x3fffff:#x} parts {n}')
        for p in range(min(n or 0, 32)):
            plo, phi = d.vec(boxes + p * 0x20), d.vec(boxes + p * 0x20 + 0x10)
            pc = [(a + b) / 2 for a, b in zip(plo, phi)]
            pd = sum((x - y) ** 2 for x, y in zip(pc, cam)) ** 0.5
            key = (p << 16) | r
            print(f'   p{p} {pd:.1f}m box {plo} {phi} listed {key in cands}')


def cafe(d, handle=0xeb55):
    """The near record's lights per part: id, level byte, state byte, distance, and
    which of the producer's early tests rejects each one (frame.rs light_filters)."""
    cam = d.vec(d.img(0x148982130))
    count = d.u32(d.img(0x148982224))
    recs = d.u64(d.img(0x148982228))
    ids = d.u32(d.img(0x1475289ac))
    idt = d.u64(d.img(0x1475289b0))
    for r in range(min(count or 0, 8192)):
        rec = recs + r * 0x50
        if (d.u32(rec + 0x40) or 0) & 0x3fffff != handle:
            continue
        owner = d.u64(rec + 0x28)
        states = d.u64(d.u64(rec + 0x38) + 8)
        parts = d.u64(owner + 0xd0)
        id_list = d.u64(owner + 0x30)
        pos = d.u64(owner)
        print(f'rec{r} owner {owner:#x} states {states:#x} group {d.u16(owner + 0x130)} camera {cam}')
        seen = {}
        for p in range(6):
            n = d.u16(parts + p * 16 + 8) or 0
            lights = d.u64(parts + p * 16)
            print(f' p{p}: {n} lights')
            for l in range(min(n, 64)):
                si = d.u16(lights + l * 2)
                lid = d.u32(id_list + si * 4)
                level, state = d.u8(states + si * 2), d.u8(states + si * 2 + 1)
                flag = d.u8(idt + lid * 24 + 0x14) if lid is not None and lid < (ids or 0) else None
                c = d.vec(pos + si * 12)
                dist = sum((a - b) ** 2 for a, b in zip(c, cam)) ** 0.5
                if lid is None or lid >= (ids or 0): why = 'id past table'
                elif not (flag or 0) & 1: why = 'id off'
                elif state & 3 != 2: why = 'state!=2'
                elif not state & 8 and level != 0xff: why = 'ODD bit3 clear level!=ff'
                elif level == 0: why = 'level 0'
                elif not state & 4: why = 'no bit 4'
                else: why = 'passes'
                seen[si] = (lid, level, state, dist, why)
                print(f'   l{si} id{lid:#x} level {level:#x} state {state:#x} idflag {flag} {dist:.1f}m -> {why}')
        return seen


if __name__ == '__main__':
    dump = Dump(sys.argv[1])
    {'lights': lights, 'cafe': cafe}[sys.argv[2] if len(sys.argv) > 2 else 'lights'](dump)
