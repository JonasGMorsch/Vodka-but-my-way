"""All lights the light job switched on in a snapshot (its output list, 0x148982290 + 32*i,
count 0x14898228c; entry: +8 owner, +0x18 id, +0x1c light index, +0x1e level), with
position (owner+0 + index*12) and distance to the camera; then, for each, the same light
(same id, position within 5 cm) looked up in another snapshot's records: on or off there."""
import sys, struct, collections
import memdump as m
def lights_on(d):
    n = d.u32(d.img(0x14898228c)) or 0
    cam = d.vec(d.img(0x148982130))
    out = []
    for i in range(n):
        e = d.img(0x148982290) + 32 * i
        owner, lid, si, lvl = d.u64(e + 8), d.u32(e + 0x18), d.u16(e + 0x1c), d.u8(e + 0x1e)
        p = d.vec((d.u64(owner) or 0) + si * 12) if owner else [float('nan')] * 3
        dist = sum((a - b) ** 2 for a, b in zip(p, cam)) ** 0.5
        out.append((dist, lid, si, lvl, p, owner))
    return cam, n, sorted(out, key=lambda x: x[0])
def all_lights(d):
    """id/position -> (level, state) over every record's lights."""
    res = {}
    n = d.u32(d.img(0x148982224)) or 0; recs = d.u64(d.img(0x148982228))
    for r in range(n):
        rec = recs + r * 0x50
        owner = d.u64(rec + 0x28); so = d.u64(rec + 0x38)
        if not owner or not so: continue
        cnt = d.u32(so); arr = d.u64(so + 8); ids = d.u64(owner + 0x30); pos = d.u64(owner)
        if not cnt or cnt > 100000 or not arr: continue
        b = d.read(arr, 2 * cnt); idb = d.read(ids, 4 * cnt) if ids else None; pb = d.read(pos, 12 * cnt) if pos else None
        if not b or not idb or not pb: continue
        for i in range(cnt):
            lid = struct.unpack_from('<I', idb, 4 * i)[0]; p = struct.unpack_from('<3f', pb, 12 * i)
            res.setdefault((lid, round(p[0], 1), round(p[1], 1), round(p[2], 1)), []).append((b[2 * i], b[2 * i + 1], r, i))
    return res
good, bad = m.Dump(sys.argv[1]), m.Dump(sys.argv[2])
cam, n, on = lights_on(good)
print(f'good: camera {[round(c,2) for c in cam]}, {n} lights switched on')
badmap = all_lights(bad)
bcam = bad.vec(bad.img(0x148982130)); print(f'bad camera {[round(c,2) for c in bcam]}, lights in records {sum(len(v) for v in badmap.values())}')
for dist, lid, si, lvl, p, owner in on[:40]:
    key = (lid, round(p[0], 1), round(p[1], 1), round(p[2], 1))
    there = badmap.get(key)
    print(f' {dist:6.2f}m id{lid:#x} at {[round(c,2) for c in p]} level {lvl:#x} | bad: {there[:2] if there else "NOT IN ANY RECORD"}')
