"""Per thread of victory.exe in an xperf dumper text: samples and the commonest innermost victory.exe
frames (for naming threads with cdb ln). usage: py -I xperf_threads.py <dump> [threads=30]"""
import sys, collections
path = sys.argv[1]; top = int(sys.argv[2]) if len(sys.argv) > 2 else 30
mods, samples, cur = set(), collections.defaultdict(list), None
with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if s.startswith('SampledProfile,'):
            cur = None
            if 'victory.exe (' in s:
                p = [x.strip() for x in s.split(',')]
                cur = [int(p[3]), int(p[4], 16)]; samples[cur[0]].append(cur)
        elif s.startswith('Stack,'):
            if cur is not None:
                p = [x.strip() for x in s.split(',')]
                try:
                    if int(p[2]) == cur[0]: cur.append(int(p[4], 16))
                except (ValueError, IndexError): pass
        elif s.startswith(('I-DCStart,', 'I-Start,')) and 'victory.exe (' in s:
            p = [x.strip() for x in s.split(',')]
            try: mods.add((int(p[3], 16), int(p[4], 16), p[8].strip('"').split(chr(92))[-1]))
            except (ValueError, IndexError): pass
mods = sorted(mods)
exe = next(b for b, e, n in mods if n.lower() == 'victory.exe'); exe_end = next(e for b, e, n in mods if n.lower() == 'victory.exe')
def name(a):
    for b, e, n in mods:
        if b <= a < e: return f"{n}+0x{a-b:x}"
    return "kernel" if a >= 0xffff000000000000 else "?"
secs = 20.0
for tid, rows in sorted(samples.items(), key=lambda kv: -len(kv[1]))[:top]:
    inner = collections.Counter(); mod = collections.Counter(); outer = collections.Counter()
    for r in rows:
        v = [a for a in r[2:] if exe <= a < exe_end]
        if v: inner[v[0] - exe] += 1; outer[v[-1] - exe] += 1
        mod[name(r[1]).split('+')[0]] += 1
    n = len(rows)
    print(f"tid {tid:6d} {n/secs/10:5.1f}% core | " + ", ".join(f"{m} {100*c/n:.0f}%" for m, c in mod.most_common(3))
          + " | outer " + " ".join(f"0x{o:x}" for o, _ in outer.most_common(2))
          + " | inner " + " ".join(f"0x{o:x}({100*c/n:.0f}%)" for o, c in inner.most_common(3)))
