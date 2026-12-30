"""Compare slot dumps (frame-<n>-slot-<label>-WxH-fF.{bc,raw}) of two captures by label: per label the content hashes."""
import os, re, sys, hashlib, collections
NAME = re.compile(r'frame-(\d+)-slot-(.+)-(\d+x\d+)-f(\d+)\.(bc|raw)$')
def load(cap):
    d = collections.defaultdict(set)
    for f in os.listdir(cap):
        m = NAME.match(f)
        if m:
            data = open(os.path.join(cap, f), 'rb').read()
            d[(m.group(2), m.group(3), m.group(4))].add((hashlib.sha1(data).hexdigest()[:10], len(data), len(set(data)) <= 1))
    return d
a, b = load(sys.argv[1]), load(sys.argv[2])
print(len(a), 'labels in A,', len(b), 'in B')
for k in sorted(set(a) | set(b)):
    ha, hb = a.get(k, set()), b.get(k, set())
    st = 'SAME' if ha and ha == hb else ('A-only' if not hb else 'B-only' if not ha else 'DIFF')
    if st != 'SAME' or '-v' in sys.argv:
        fmt = lambda s: ' '.join(f"{h}{'(blank)' if z else ''}/{n}" for h, n, z in sorted(s))
        print(f'{st:6} {k[0]:28} {k[1]:>9} f{k[2]:3}  A[{fmt(ha)}]  B[{fmt(hb)}]')
