import sys, collections
import memdump as m
g = m.Dump(sys.argv[1])
cam = g.vec(g.img(0x148982130)); n = g.u32(g.img(0x14898228c))
recs = g.u64(g.img(0x148982228)); rc = g.u32(g.img(0x148982224))
own = {}
for r in range(rc):
    rec = recs + r * 0x50
    lo, hi = g.vec(rec), g.vec(rec + 0x10)
    c = [(a + b) / 2 for a, b in zip(lo, hi)]
    own[g.u64(rec + 0x28)] = (r, sum((x - y) ** 2 for x, y in zip(c, cam)) ** 0.5, g.u32(rec + 0x40) & 0x3fffff, g.u8(rec + 0x44))
by = collections.defaultdict(list)
for i in range(n):
    e = g.img(0x148982290) + 32 * i
    o = g.u64(e + 8); by[o].append((g.u32(e + 0x18), g.u16(e + 0x1c), g.u8(e + 0x1e), g.u8(e + 0x1f), g.u64(e), g.u64(e + 0x10)))
print(f'{n} on, camera {[round(c,2) for c in cam]}')
for o, ls in sorted(by.items(), key=lambda kv: own.get(kv[0], (0, 1e9))[1]):
    r = own.get(o)
    print(f' owner {o:#x} rec {r} : {len(ls)} lights; first {[(hex(a), b, hex(c), hex(d)) for a,b,c,d,_,_ in ls[:6]]} e0 {ls[0][4]:#x} e10 {ls[0][5]:#x}')
