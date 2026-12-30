"""Registers of every pipeline in an RGP capture, from the code objects'
PAL metadata (msgpack in the ELF note): per hardware stage, VGPRs, SGPRs,
scratch, wave size.  Prints a summary; with a second capture, compares.

    python rgp_regs.py <a.rgp> [<b.rgp>]
"""
import struct
import sys
import statistics


def unpack(b, i):
    """A tiny msgpack decoder: (value, next index)."""
    c = b[i]
    if c <= 0x7F:
        return c, i + 1
    if 0x80 <= c <= 0x8F:
        return _map(b, i + 1, c & 0x0F)
    if 0x90 <= c <= 0x9F:
        return _arr(b, i + 1, c & 0x0F)
    if 0xA0 <= c <= 0xBF:
        n = c & 0x1F
        return b[i + 1:i + 1 + n].decode("latin1"), i + 1 + n
    if c >= 0xE0:
        return c - 256, i + 1
    if c == 0xC0:
        return None, i + 1
    if c == 0xC2:
        return False, i + 1
    if c == 0xC3:
        return True, i + 1
    fmt = {0xCC: ">B", 0xCD: ">H", 0xCE: ">I", 0xCF: ">Q", 0xD0: ">b", 0xD1: ">h", 0xD2: ">i", 0xD3: ">q", 0xCA: ">f", 0xCB: ">d"}
    if c in fmt:
        s = struct.calcsize(fmt[c])
        return struct.unpack_from(fmt[c], b, i + 1)[0], i + 1 + s
    if c in (0xD9, 0xDA, 0xDB):
        s = {0xD9: 1, 0xDA: 2, 0xDB: 4}[c]
        n = int.from_bytes(b[i + 1:i + 1 + s], "big")
        return b[i + 1 + s:i + 1 + s + n].decode("latin1"), i + 1 + s + n
    if c in (0xC4, 0xC5, 0xC6):
        s = {0xC4: 1, 0xC5: 2, 0xC6: 4}[c]
        n = int.from_bytes(b[i + 1:i + 1 + s], "big")
        return b[i + 1 + s:i + 1 + s + n], i + 1 + s + n
    if c in (0xDC, 0xDD):
        s = 2 if c == 0xDC else 4
        return _arr(b, i + 1 + s, int.from_bytes(b[i + 1:i + 1 + s], "big"))
    if c in (0xDE, 0xDF):
        s = 2 if c == 0xDE else 4
        return _map(b, i + 1 + s, int.from_bytes(b[i + 1:i + 1 + s], "big"))
    raise ValueError(f"msgpack byte {c:#x} at {i}")


def _map(b, i, n):
    m = {}
    for _ in range(n):
        k, i = unpack(b, i)
        v, i = unpack(b, i)
        m[k] = v
    return m, i


def _arr(b, i, n):
    a = []
    for _ in range(n):
        v, i = unpack(b, i)
        a.append(v)
    return a, i


def pipelines(path):
    d = open(path, "rb").read()
    key = b"\xb0amdpal.pipelines"
    out = []
    at = d.find(key)
    while at != -1:
        # The key's value: the array of pipelines.
        try:
            arr, _ = unpack(d, at + len(key))
            meta = {"amdpal.pipelines": arr} if isinstance(arr, list) else None
        except Exception:
            meta = None
        if isinstance(meta, dict):
            for p in meta.get("amdpal.pipelines") or []:
                hw = p.get(".hardware_stages", {})
                stages = {}
                for st, v in hw.items():
                    stages[st] = (v.get(".vgpr_count"), v.get(".sgpr_count"), v.get(".scratch_memory_size", 0), v.get(".wavefront_size"))
                h = p.get(".internal_pipeline_hash")
                out.append((tuple(h) if isinstance(h, list) else h, p.get(".type") or p.get(".api"), stages))
        at = d.find(key, at + 1)
    # One per internal hash.
    seen = {}
    for h, t, s in out:
        seen.setdefault(h, (t, s))
    return seen


def summary(name, ps):
    print(f"== {name}: {len(ps)} pipelines")
    by = {}
    for h, (t, s) in ps.items():
        for st, (vg, sg, sc, w) in s.items():
            if vg is None:
                continue
            by.setdefault(st, []).append((vg, sc or 0, w))
    for st, v in sorted(by.items()):
        vg = [x[0] for x in v]
        print(f"  {st:5} n={len(v):5} vgprs mean {statistics.mean(vg):6.1f} median {statistics.median(vg):5.0f}"
              f"  >=128: {sum(x >= 128 for x in vg):4}  >=192: {sum(x >= 192 for x in vg):4}  256: {sum(x >= 256 for x in vg):3}"
              f"  scratch>0: {sum(x[1] > 0 for x in v):3}  wave64: {sum(x[2] == 64 for x in v)}")
    return by


def main():
    a = pipelines(sys.argv[1])
    summary(sys.argv[1].split("\\")[-1], a)
    if len(sys.argv) > 2:
        b = pipelines(sys.argv[2])
        summary(sys.argv[2].split("\\")[-1], b)


if __name__ == "__main__":
    main()
