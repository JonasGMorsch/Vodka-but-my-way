"""Light intensity per id as 0x14004bd60 computes it, from a VICTORY_MEM_DUMP snapshot."""
import sys, struct
import memdump as m
d = m.Dump(sys.argv[1])
ids = d.u32(d.img(0x1475289ac)); idt = d.u64(d.img(0x1475289b0)); sets = d.u64(d.img(0x1475289a0))
dflt = d.f32(d.img(0x145fc6ed8))
print('ids', ids, 'table', hex(idt), 'sets', hex(sets), 'default', dflt, 'ctx', hex(d.u64(d.img(0x147528a10)) or 0))
for lid in [int(x, 16) for x in sys.argv[2:]]:
    e = idt + lid * 24
    raw = d.read(e, 24)
    a, b, _, c = struct.unpack('<IIII', raw[:16]); flag = raw[0x14]
    s = f'id{lid:#x} raw {raw.hex()} flag {flag:#x}'
    if not flag & 1:
        s += ' -> 0 (off)'
    elif flag & 6 == 2:
        p = d.u64(d.u64(sets + a * 32 + 8) + b * 64 + 8) + c * 16 + 4
        s += f' -> static {d.f32(p)}'
    elif flag & 8:
        s += f' -> default {dflt}'
    else:
        p = d.u64(d.u64(sets + a * 32 + 8) + b * 64 + 0x18) + c * 32
        keys = [d.f32(p + k) for k in (0, 4, 8, 12)]
        s += f' -> animated: keys {keys} limit {d.u32(p + 0x14)} (flag bit2 {flag & 2}) block {d.read(p, 32).hex()}'
    print(s)
