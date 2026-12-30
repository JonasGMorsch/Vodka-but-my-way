"""For one thread in an xperf dumper text: which frames sit directly under (callees of) a given
victory.exe offset, and the self PCs inside it. usage: py -I xperf_callees.py <dump> <tid> <hexoff> [...]"""
import sys, collections
path, tid = sys.argv[1], int(sys.argv[2])
targets = [int(x, 16) for x in sys.argv[3:]]
mods, rows, cur = set(), [], None
with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if s.startswith('SampledProfile,'):
            cur = None
            p = [x.strip() for x in s.split(',')]
            if 'victory.exe (' in s and int(p[3]) == tid:
                cur = [int(p[4], 16)]
                rows.append(cur)
        elif s.startswith('Stack,'):
            if cur is not None:
                p = [x.strip() for x in s.split(',')]
                try:
                    if int(p[2]) == tid:
                        cur.append(int(p[4], 16))
                except (ValueError, IndexError):
                    pass
        elif s.startswith(('I-DCStart,', 'I-Start,')) and 'victory.exe (' in s:
            p = [x.strip() for x in s.split(',')]
            try:
                mods.add((int(p[3], 16), int(p[4], 16), p[8].strip('"').split('\\')[-1]))
            except (ValueError, IndexError):
                pass
mods = sorted(mods)
def name(a):
    for b, e, n in mods:
        if b <= a < e:
            return f"{n}+0x{a - b:x}"
    return "kernel" if a >= 0xffff000000000000 else f"0x{a:x}"
exe = next((b for b, e, n in mods if n.lower() == 'victory.exe'), None)
print(f"{len(rows)} samples of tid {tid}")
for t in targets:
    addr = exe + t
    under = collections.Counter()
    n = 0
    for r in rows:
        # r[0] is the PC, r[1] the same PC as stack frame 0 usually; find the target in the stack
        stack = r[1:]
        if addr in stack:
            n += 1
            i = stack.index(addr)
            under[name(stack[i - 1]) if i > 0 else 'SELF ' + name(r[0])] += 1
    print(f"\n== victory.exe+0x{t:x}: on the stack in {n} samples ({100*n/max(1,len(rows)):.1f}%); directly under it:")
    for f, c in under.most_common(12):
        print(f"   {100*c/max(1,n):5.1f}%  {f}")
