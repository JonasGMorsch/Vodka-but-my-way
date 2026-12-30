"""One thread of victory.exe in an xperf dumper text: self by module, and the commonest victory.exe
frames on the stack (inclusive) with their share. usage: py -I xperf_tid.py <dump> <tid> [n=40]"""
import sys, collections
path, tid = sys.argv[1], int(sys.argv[2]); top = int(sys.argv[3]) if len(sys.argv) > 3 else 40
mods, rows, cur = set(), [], None
with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if s.startswith('SampledProfile,'):
            cur = None
            p = [x.strip() for x in s.split(',')]
            if 'victory.exe (' in s and int(p[3]) == tid:
                cur = [int(p[4], 16)]; rows.append(cur)
        elif s.startswith('Stack,'):
            if cur is not None:
                p = [x.strip() for x in s.split(',')]
                try:
                    if int(p[2]) == tid: cur.append(int(p[4], 16))
                except (ValueError, IndexError): pass
        elif s.startswith(('I-DCStart,', 'I-Start,')) and 'victory.exe (' in s:
            p = [x.strip() for x in s.split(',')]
            try: mods.add((int(p[3], 16), int(p[4], 16), p[8].strip('"').split(chr(92))[-1]))
            except (ValueError, IndexError): pass
mods = sorted(mods)
def name(a):
    for b, e, n in mods:
        if b <= a < e: return f"{n}+0x{a-b:x}"
    return "kernel" if a >= 0xffff000000000000 else "?"
n = len(rows)
print(f"tid {tid}: {n} samples = {n/200:.1f}% of a core over 20 s")
selfm = collections.Counter(name(r[0]).split('+')[0] for r in rows)
print("self by module:", ", ".join(f"{m} {100*c/n:.0f}%" for m, c in selfm.most_common(8)))
inc = collections.Counter()
for r in rows: inc.update(set(name(a) for a in r[1:] if name(a).startswith('victory.exe')))
print("victory.exe frames on the stack (share of this thread):")
for f, c in inc.most_common(top): print(f"  {100*c/n:5.1f}%  {f}")
