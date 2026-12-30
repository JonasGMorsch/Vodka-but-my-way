"""Which of our saved shaders the heaviest-register pipelines of an RGP
capture are: the capture's .api_shader_hash (the DXIL container's HASH part)
matched against the HASH part of each saved .dxil.

    python rgp_match.py <capture.rgp> <shaders dir> [min vgprs]
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(__file__))
from rgp_regs import unpack  # noqa: E402


def dxil_hash(path):
    d = open(path, "rb").read()
    n = struct.unpack_from("<I", d, 28)[0]
    for o in struct.unpack_from("<%dI" % n, d, 32):
        if d[o:o + 4] == b"HASH":
            return d[o + 12:o + 28]  # after fourcc, size, flags
    return None


def main():
    rgp, shaders = sys.argv[1], sys.argv[2]
    least = int(sys.argv[3]) if len(sys.argv) > 3 else 192
    by_hash = {}
    for f in os.listdir(shaders):
        if f.endswith(".dxil"):
            h = dxil_hash(os.path.join(shaders, f))
            if h:
                by_hash[h] = f
    d = open(rgp, "rb").read()
    key = b"\xb0amdpal.pipelines"
    at = d.find(key)
    seen = set()
    while at != -1:
        try:
            arr, _ = unpack(d, at + len(key))
        except Exception:
            arr = []
        for p in arr if isinstance(arr, list) else []:
            hw = p.get(".hardware_stages", {})
            shaders_of = p.get(".shaders", {})
            for api_stage, s in shaders_of.items():
                hwst = (s.get(".hardware_mapping") or [None])[0]
                v = hw.get(hwst, {}) if hwst else {}
                vg = v.get(".vgpr_count") or 0
                if vg < least:
                    continue
                h = s.get(".api_shader_hash")
                if not isinstance(h, list):
                    continue
                raw = struct.pack("<QQ", h[0], h[1])
                name = by_hash.get(raw) or by_hash.get(struct.pack(">QQ", h[0], h[1]))
                tag = (api_stage, name, vg)
                if tag in seen:
                    continue
                seen.add(tag)
                print(f"{api_stage:8} {hwst:4} vgprs {vg:3} sgprs {v.get('.sgpr_count')} scratch {v.get('.scratch_memory_size', 0):5} wave {v.get('.wavefront_size')}  {name}")
        at = d.find(key, at + 1)


if __name__ == "__main__":
    main()
