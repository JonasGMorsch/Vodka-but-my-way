"""Self time per innermost victory function for one named thread, and for kernel-leaf samples the
kernel/system function + the innermost victory function that called it. Streaming over an xperf dump.
py selfk.py DUMP THREADS_CSV PID NAME FPS"""
import sys, csv, re, collections
dump, tcsv, pid, want, fps = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], float(sys.argv[5])
names = {r['tid']: r['name'] for r in csv.DictReader(open(tcsv)) if r['tid'] != '0'}
tids = {t for t, n in names.items() if n == want}
pidtag = '(%s)' % pid
KMOD = ('ntoskrnl.exe', 'ntkrnlmp.exe', 'ntdll.dll', 'KernelBase.dll', 'kernel32.dll', 'win32u.dll', 'hal.dll')
def norm(f): return re.sub(r'::closure\$\d+', '', re.sub(r'<[^<>]*(<[^<>]*>[^<>]*)*>', '<..>', f))[:100]
selfc = collections.Counter(); kpair = collections.Counter(); kleaf = collections.Counter(); n = 0
path2 = collections.Counter()
cur = False; fr = []
def take():
    global n
    if not fr: return
    n += 1
    v = [norm(f[12:]) for f in fr if f.startswith('victory.exe!') and f[12:].startswith(('victory', 'std::sys::sync', 'std::thread'))]
    inner = v[0] if v else '-'
    parent = v[1] if len(v) > 1 else '-'
    selfc[inner] += 1
    path2[inner + '  <-  ' + parent] += 1
    mod = fr[0].split('!')[0]
    if mod in KMOD or mod.endswith('.sys'):
        k = next((f for f in fr if not (f.split('!')[0] in ('ntoskrnl.exe', 'ntkrnlmp.exe', 'hal.dll') or f.split('!')[0].endswith('.sys'))), fr[0])
        kleaf[k[:80]] += 1
        kpair[(inner, k[:70])] += 1
for line in open(dump, encoding='utf-8', errors='replace'):
    s = line.lstrip()
    if s.startswith('Stack,'):
        if cur:
            p = s.split(',', 5)
            if len(p) >= 6: fr.append(p[5].strip())
        continue
    if cur:
        take(); cur = False; fr = []
    if s.startswith('SampledProfile,') and pidtag in s:
        p = [x.strip() for x in s.split(',')]
        cur = len(p) > 3 and p[3] in tids
ms = lambda c: c / max(n, 1) * (n / 1000.0) / max(1, 1) 
span_s = n / 1000.0  # samples at 1 kHz on-CPU only; per frame = c / (frames)
print(f'{want}: {n} samples')
frames = None
def pf(c): return c * 1.0 / 1000 * fps and c / (n / 1000 * 1) 
print('== self (innermost victory fn), ms/frame at', fps, 'fps over the capture')
# frames in capture ~ capture seconds * fps; capture seconds ~ unknown here; use 24.9 s like incl.py header
for k, v in selfc.most_common(30): print(f'  {v:6d}  {v/24.9/fps:6.2f}  {k}')
print('== self with parent')
for k, v in path2.most_common(30): print(f'  {v:6d}  {v/24.9/fps:6.2f}  {k}')
print('== kernel-leaf samples: system function (first non-kernel frame)')
for k, v in kleaf.most_common(15): print(f'  {v:6d}  {v/24.9/fps:6.2f}  {k}')
print('== kernel: (our innermost fn, system fn)')
for (a, b), v in kpair.most_common(25): print(f'  {v:6d}  {v/24.9/fps:6.2f}  {a}  ->  {b}')
