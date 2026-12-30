"""Minimal HII IFR dumper: py -I ifr.py hii.bin > ifr.txt  (one line per question: list, varstore name, offset, width, prompt, options/defaults)"""
import struct, sys
d = open(sys.argv[1], 'rb').read()
def strings(pkg):
    hdrsize = struct.unpack_from('<I', pkg, 4)[0]
    lang = pkg[46:hdrsize].split(b'\0')[0].decode(errors='replace')
    p = hdrsize; sid = 1; out = {}
    while p < len(pkg):
        t = pkg[p]
        if t == 0x00: break
        if t == 0x14:
            e = p + 1
            while pkg[e:e+2] != b'\0\0': e += 2
            out[sid] = pkg[p+1:e].decode('utf-16le', errors='replace'); sid += 1; p = e + 2
        elif t == 0x15:
            e = p + 2
            while pkg[e:e+2] != b'\0\0': e += 2
            out[sid] = pkg[p+2:e].decode('utf-16le', errors='replace'); sid += 1; p = e + 2
        elif t == 0x16:  # UCS2 strings
            n = struct.unpack_from('<H', pkg, p+1)[0]; e = p + 3
            for _ in range(n):
                s = e
                while pkg[e:e+2] != b'\0\0': e += 2
                out[sid] = pkg[s:e].decode('utf-16le', errors='replace'); sid += 1; e += 2
            p = e
        elif t == 0x21: sid += pkg[p+1]; p += 2
        elif t == 0x22: sid += struct.unpack_from('<H', pkg, p+1)[0]; p += 3
        elif t == 0x10: p += pkg[p+2]
        elif t == 0x11: p += struct.unpack_from('<H', pkg, p+2)[0]
        elif t == 0x12: p += struct.unpack_from('<I', pkg, p+2)[0]
        elif t in (0x20,): sid += 1; p += 3   # duplicate
        else: break
    return lang, out
off = 0; li = 0
while off + 20 <= len(d):
    ln = struct.unpack_from('<I', d, off + 16)[0]
    if ln < 24: break
    pkgs = []; p = off + 20
    while p + 4 <= off + ln:
        h = struct.unpack_from('<I', d, p)[0]; plen = h & 0xFFFFFF; t = h >> 24
        if plen < 4: break
        pkgs.append((t, d[p:p+plen])); p += plen
        if t == 0xDF: break
    S = {}
    for t, pk in pkgs:
        if t == 4:
            lang, s = strings(pk)
            if lang.startswith('en') and not S: S = s
    for t, pk in pkgs:
        if t != 2: continue
        q = 4; stores = {}; cur = None
        while q + 2 <= len(pk):
            op = pk[q]; l = pk[q+1] & 0x7F
            if l < 2: break
            body = pk[q:q+l]
            if op == 0x24 and l >= 22:  # varstore
                vid, size = struct.unpack_from('<HH', body, 18); name = body[22:].split(b'\0')[0].decode(errors='replace')
                stores[vid] = name
            elif op == 0x26 and l >= 24:  # varstore efi
                vid = struct.unpack_from('<H', body, 2)[0]; name = body[28:].split(b'\0')[0].decode(errors='replace') if l > 28 else '?'
                stores[vid] = name
            elif op in (0x05, 0x06, 0x07):  # one_of, checkbox, numeric
                prompt, help_, qid, vid, voff, qf = struct.unpack_from('<HHHHHB', body, 2)
                kind = {5: 'oneof', 6: 'check', 7: 'num'}[op]
                width = 1
                if op in (5, 7): width = 1 << (body[13] & 3)
                extra = ''
                if op == 7:
                    fmt = {1: '<BBB', 2: '<HHH', 4: '<III', 8: '<QQQ'}[width]
                    mn, mx, st = struct.unpack_from(fmt, body, 14); extra = f'min {mn} max {mx}'
                cur = [li, stores.get(vid, vid), voff, width, kind, S.get(prompt, f'#{prompt}'), extra, []]
                print_later = cur
                QS.append(cur) if 'QS' in globals() else globals().__setitem__('QS', [cur])
            elif op == 0x09 and cur is not None:  # option
                sid, fl, ty = struct.unpack_from('<HBB', body, 2)
                val = int.from_bytes(body[6:l], 'little')
                cur[7].append(f"{'*' if fl & 0x10 else ''}{'m' if fl & 0x20 else ''}{val}={S.get(sid, sid)}")
            elif op == 0x5B and cur is not None:  # default
                did, ty = struct.unpack_from('<HB', body, 2)
                val = int.from_bytes(body[5:l], 'little'); cur[6] += f' default[{did}]={val}'
            q += l
    off += ln; li += 1
for c in globals().get('QS', []):
    print(f'L{c[0]} {c[1]}@{c[2]:#06x} w{c[3]} {c[4]} | {c[5]} | {c[6]} | {"; ".join(c[7])[:300]}')
