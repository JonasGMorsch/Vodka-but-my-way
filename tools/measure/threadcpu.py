"""Where one thread's CPU goes, from an xperf dumper text (SampledProfile with stacks). Streaming.

Usage: py threadcpu.py tprofNNN.dump.txt PID TID [TID ...] [--out out.txt]
Per sample: leaf module; the leaf function where symbols exist; the first victory.exe frame from the
leaf (our runtime called by the title) and whether any victory.exe frame is on the stack at all; the
title image's leaf address bucket (4 KiB) where the leaf is in the title.
"""
import sys, collections, re

args = [a for a in sys.argv[1:] if not a.startswith('--')]
dump, pid, tids = args[0], args[1], set(args[2:])
out = open(sys.argv[sys.argv.index('--out') + 1], 'w', encoding='utf-8') if '--out' in sys.argv else sys.stdout
pidtag = '(%s)' % pid
n = 0
leafmod = collections.Counter()
leaffn = collections.Counter()
ours = collections.Counter()      # first victory.exe frame from the leaf
ours_any = 0
per = collections.defaultdict(lambda: [0, 0, collections.Counter(), collections.Counter()])
cur_tid = None
title_leaf = collections.Counter()
kernel_from = collections.Counter()  # for kernel leaves: first non-kernel frame


def short(fn, k=120):
    return re.sub(r'<[^<>]*(<[^<>]*>[^<>]*)*>', '<..>', fn)[:k]


KMODS = ('ntoskrnl.exe', 'ntkrnlmp.exe', 'ntdll.dll', 'KernelBase.dll', 'kernel32.dll', 'hal.dll')


def take(frames):
    global n, ours_any
    if not frames:
        return
    n += 1
    pt = per[cur_tid]
    pt[0] += 1
    pt[3][frames[0].split('!')[0]] += 1
    vv = next((f for f in frames if f.startswith('victory.exe!')), None)
    if vv:
        pt[1] += 1
        pt[2][short(vv[len('victory.exe!'):], 70)] += 1
    leaf = frames[0]
    mod = leaf.split('!')[0]
    leafmod[mod] += 1
    leaffn[short(leaf)] += 1
    v = next((f for f in frames if f.startswith('victory.exe!')), None)
    if v:
        ours_any += 1
        ours[short(v[len('victory.exe!'):])] += 1
    if mod.startswith('victory-image'):
        a = leaf.split('!')[1]
        try:
            title_leaf[hex(int(a, 16) & ~0xfff)] += 1
        except ValueError:
            pass
    if mod in KMODS or mod.endswith('.sys'):
        f = next((f for f in frames if f.split('!')[0] not in KMODS and not f.split('!')[0].endswith('.sys')), '-')
        kernel_from[short(f)] += 1


cur = False
frames = []
for line in open(dump, encoding='utf-8', errors='replace'):
    s = line.lstrip()
    if s.startswith('Stack,'):
        if cur:
            p = [x.strip() for x in s.split(',', 5)]
            if len(p) >= 6:
                frames.append(p[5])
        continue
    if cur:
        take(frames)
        cur, frames = False, []
    if s.startswith('SampledProfile,') and pidtag in s:
        p = [x.strip() for x in s.split(',')]
        if len(p) > 3 and p[3] in tids:
            cur = True
            cur_tid = p[3]
take(frames) if cur else None

print(f'threads {sorted(tids)}: {n} samples (~{n} ms at 1 kHz); a victory.exe frame on the stack in {100*ours_any/max(n,1):.1f}%', file=out)
print('\n== per thread: samples, % under our runtime, leaf modules, top runtime frames', file=out)
for t, (c, o, fr, mods) in sorted(per.items(), key=lambda x: -x[1][0]):
    print(f'  tid {t}: {c} samples, {100*o/max(c,1):.0f}% ours | ' + ', '.join(f'{m[:16]} {100*v/c:.0f}%' for m, v in mods.most_common(3)), file=out)
    for k, v in fr.most_common(4):
        print(f'        {100*v/c:5.1f}%  {k}', file=out)
print('\n== leaf module', file=out)
for k, v in leafmod.most_common(15):
    print(f'  {v:7d} {100*v/n:5.1f}%  {k}', file=out)
print('\n== first victory.exe frame from the leaf (our runtime under the title)', file=out)
for k, v in ours.most_common(30):
    print(f'  {v:7d} {100*v/n:5.1f}%  {k}', file=out)
print('\n== kernel/system leaves: first caller outside the kernel', file=out)
for k, v in kernel_from.most_common(15):
    print(f'  {v:7d} {100*v/n:5.1f}%  {k}', file=out)
print('\n== leaf function', file=out)
for k, v in leaffn.most_common(25):
    print(f'  {v:7d} {100*v/n:5.1f}%  {k}', file=out)
print('\n== title image leaf, 4 KiB buckets', file=out)
for k, v in title_leaf.most_common(15):
    print(f'  {v:7d} {100*v/n:5.1f}%  {k}', file=out)
