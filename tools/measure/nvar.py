"""List AMI NVAR entries in a ROM region: py -I nvar.py rom [start] [end]"""
import struct, sys
d = open(sys.argv[1], 'rb').read()
lo = int(sys.argv[2], 0) if len(sys.argv) > 2 else 0; hi = int(sys.argv[3], 0) if len(sys.argv) > 3 else len(d)
def walk(d, lo, hi, depth=0, out=None):
    out = [] if out is None else out
    p = d.find(b'NVAR', lo)
    while 0 <= p < hi:
        size = struct.unpack_from('<H', d, p + 4)[0]; nxt = int.from_bytes(d[p+6:p+9], 'little'); attr = d[p + 9]
        if size < 10 or p + size > len(d): p = d.find(b'NVAR', p + 4); continue
        q = p + 10; name = ''; guid = None
        if attr & 0x01 == 0 or True:
            pass
        datonly = attr & 0x08; gflag = attr & 0x04; ascii = attr & 0x02
        if not datonly:
            if gflag: guid = d[q:q+16].hex(); q += 16
            else: guid = f'idx{d[q]}'; q += 1
            if ascii:
                e = d.index(b'\0', q); name = d[q:e].decode(errors='replace'); q = e + 1
            else:
                e = q
                while d[e:e+2] != b'\0\0': e += 2
                name = d[q:e].decode('utf-16le', errors='replace'); q = e + 2
        dsz = p + size - q
        valid = attr & 0x80
        out.append((depth, p, size, attr, guid, name, q, dsz))
        print(f"{'  '*depth}{p:#09x} size {size:5} attr {attr:#04x}{' VALID' if valid else ' old'}{' DATAONLY' if datonly else ''} next {nxt:#x} {guid} '{name}' data@{q:#x} {dsz}")
        if name in ('StdDefaults', 'MfgDefaults') and depth == 0:
            walk(d, q, q + dsz, depth + 1, out)
        p = p + size if size >= 10 else p + 4
        n2 = d.find(b'NVAR', p)
        if n2 != p: 
            if n2 < 0 or n2 >= hi: break
            p = n2
    return out
walk(d, lo, hi)
