"""For samples of a thread group whose stack contains FUNC and whose leaf is in the kernel: the boundary frame
(first non-ntoskrnl frame from the leaf, e.g. ntdll!NtXxx or a victory fn = page fault) counted.
Usage: py kfrom.py dump threads.csv PID thread FUNC"""
import sys, csv, collections
dump, tcsv, pid, want, func = sys.argv[1:6]
names = {r['tid']: r['name'] for r in csv.DictReader(open(tcsv)) if r['tid'] != '0'}
tids = {t for t, n in names.items() if n == want}
pidtag = '(%s)' % pid
c = collections.Counter(); n = 0
cur = None; fr = []
def flush():
    global cur, fr, n
    if cur and any(func in f for f in fr) and fr and fr[0].startswith('ntoskrnl'):
        n += 1
        b = next((f for f in fr if not f.startswith('ntoskrnl')), '-')
        ours = [f for f in fr if f.startswith('victory.exe!')][:2]
        c[(b[:40], ' <- '.join(o[12:100] for o in ours))] += 1
    cur, fr = None, []
for line in open(dump, encoding='utf-8', errors='replace'):
    s = line.lstrip()
    if s.startswith('Stack,'):
        if cur:
            p = s.split(',', 5)
            if p[1].strip() == cur[0] and p[2].strip() == cur[1]:
                fr.append(p[5].strip())
        continue
    if cur: flush()
    if s.startswith('SampledProfile,') and pidtag in s:
        p = [x.strip() for x in s.split(',')]
        if p[3] in tids: cur = (p[1], p[3])
flush()
print(f'{func}: {n} kernel-leaf samples')
for (b, nx), k in c.most_common(15):
    print(f'  {k:6d} {100*k/max(n,1):5.1f}%  {b}  {("<- " + nx) if nx else ""}')
