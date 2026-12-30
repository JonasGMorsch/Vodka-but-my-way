"""Annotated diff of StdDefaults IntelSetup/Setup between two ROMs: py -I defs.py a.rom b.rom"""
import re, sys, struct
def store(rom, name):
    d = open(rom, 'rb').read(); base = d.find(b'StdDefaults'); i = d.find(b'NVAR', base)
    while i > 0:
        size = struct.unpack_from('<H', d, i + 4)[0]; q = i + 11
        e = d.index(b'\0', q); n = d[q:e].decode(errors='replace')
        if n == name: return d[e+1:i+size], e + 1
        i = d.find(b'NVAR', i + size)
        if i - base > 0x10000: break
Q = {}
for l in open('ifr.txt', encoding='utf-8'):
    m = re.match(r'L\d+ (\w+)@0x([0-9a-f]+) w(\d) (\w+) \| (.*?) \|(.*)', l)
    if m: Q.setdefault((m[1], int(m[2], 16)), (int(m[3]), m[5], m[6].strip()[:120]))
for name in ('IntelSetup', 'Setup'):
    (a, ao), (b, bo) = store(sys.argv[1], name), store(sys.argv[2], name)
    print(f'== {name}: {len(a)} vs {len(b)} bytes, data at {ao:#x} / {bo:#x}')
    for o in range(min(len(a), len(b))):
        if a[o] != b[o]:
            q = Q.get((name, o)) or Q.get((name, o - 1))
            print(f'  {o:#06x}: {a[o]:3} -> {b[o]:3}   {q[1] if q else "?"}  {q[2] if q else ""}')
