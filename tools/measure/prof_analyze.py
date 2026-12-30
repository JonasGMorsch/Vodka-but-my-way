"""Per-thread CPU + wait analysis of an xperf dumper text (with -stacktimeshifting -symbols).
Usage: py prof_analyze.py prof155.dump.txt run155.threads.csv PID [out.txt]
- CPU: SampledProfile samples per thread group; top 'own' frame (first victory.exe frame from the leaf up);
  for kernel/ntdll leaf samples, the victory.exe caller that went into the kernel.
- WAIT: CSwitch events where our thread is switched IN carry WaitTime (how long it waited) and a stack
  (where it waited); grouped by thread group and the first victory.exe frame.
- WAKE: ReadyThread events: which thread group readies which (who our threads wait on)."""
import sys, csv, collections, re

dump, tcsv, pid = sys.argv[1], sys.argv[2], sys.argv[3]
out = open(sys.argv[4], 'w', encoding='utf-8') if len(sys.argv) > 4 else sys.stdout
names = {}
for r in csv.DictReader(open(tcsv)):
    if r['tid'] != '0':
        names[r['tid']] = r['name']
def group(tid):
    n = names.get(tid, '?')
    if n == '-':
        return 'TITLE'
    return re.sub(r'[-_]?\d+$', '', n) if n.startswith('victory') else n
KERN = ('ntoskrnl.exe', 'ntkrnlmp.exe', 'ntdll.dll', 'KernelBase.dll', 'kernel32.dll', 'win32u.dll')
def own(frames):
    """first (leaf-most) frame in our code; skip std/alloc/core plumbing to the first victory_* if possible"""
    first = None
    for f in frames:
        if f.startswith('victory.exe!'):
            fn = f[len('victory.exe!'):]
            if first is None: first = fn
            if fn.startswith('victory'):
                return fn if first.startswith('victory') else first.split('<')[0] + ' <- ' + fn
    return first
def short(fn, n=110):
    fn = re.sub(r'<[^<>]*(<[^<>]*>[^<>]*)*>', '<..>', fn or '-')
    return fn[:n]

cpu = collections.Counter(); cpu_fn = collections.defaultdict(collections.Counter)
kern = collections.Counter(); kern_fn = collections.defaultdict(collections.Counter)
leafmod = collections.defaultdict(collections.Counter)
wait = collections.Counter(); wait_fn = collections.defaultdict(collections.Counter); wait_n = collections.Counter()
wake = collections.defaultdict(collections.Counter)
cur = None  # (kind, ts, tid, extra)
frames = []
tag = '(%s)' % pid
def flush():
    global cur, frames
    if cur:
        kind, tid, extra = cur
        g = group(tid)
        if kind == 'S':
            cpu[g] += 1
            leaf = frames[0].split('!')[0] if frames else 'Unknown'
            leafmod[g][leaf if leaf in KERN or leaf.startswith('victory') or leaf in ('amdxc64.dll', 'D3D12Core.dll', 'D3D12.dll') else 'other'] += 1
            o = own(frames)
            cpu_fn[g][short(o)] += 1
            if leaf in KERN:
                kern[g] += 1; kern_fn[g][short(o)] += 1
        elif kind == 'C':
            w = extra
            wait[g] += w; wait_n[g] += 1
            wait_fn[g][short(own(frames))] += w
    cur = None; frames = []
for line in open(dump, encoding='utf-8', errors='replace'):
    p = line.split(',')
    if len(p) < 3:
        continue
    ev = p[0].strip()
    if ev == 'Stack':
        if cur and p[2].strip() == cur[1]:
            frames.append(p[5].strip() if len(p) > 5 else '')
        continue
    flush()
    if ev == 'SampledProfile' and tag in p[2]:
        cur = ('S', p[3].strip(), None)
    elif ev == 'CSwitch' and tag in p[2]:
        try: w = int(p[7])
        except ValueError: w = 0
        cur = ('C', p[3].strip(), w)
    elif ev == 'ReadyThread' and tag in p[4] and tag in p[2]:
        wake[group(p[5].strip())][group(p[3].strip())] += 1
flush()
tot = sum(cpu.values())
pr = lambda *a: print(*a, file=out)
pr('CPU samples (1 ms each, all CPUs) in %s: %d' % (pid, tot))
for g, n in cpu.most_common(14):
    pr('\n== %-22s %6d samples (%4.1f cores)  kernel-leaf %4.1f%%  leaf modules: %s' % (
        g, n, n / 3000, 100 * kern[g] / n, ', '.join('%s %d%%' % (m, 100 * c // n) for m, c in leafmod[g].most_common(5))))
    pr('   CPU by our function:')
    for fn, c in cpu_fn[g].most_common(10): pr('     %5.1f%%  %s' % (100 * c / n, fn))
    if kern[g]:
        pr('   KERNEL time entered from:')
        for fn, c in kern_fn[g].most_common(6): pr('     %5.1f%%  %s' % (100 * c / kern[g], fn))
pr('\n\n#### WAITS (time a thread was switched out before running again; units = 100ns ticks summed over 3 s) ####')
for g, w in wait.most_common(12):
    pr('\n== %-22s waited %.0f ms total over %d switches' % (g, w / 1e4, wait_n[g]))
    for fn, c in wait_fn[g].most_common(8): pr('     %5.1f%%  %s' % (100 * c / max(w, 1), fn))
pr('\n\n#### WHO WAKES WHOM (ReadyThread counts: woken group <- waker group) ####')
for g in sorted(wake, key=lambda k: -sum(wake[k].values()))[:12]:
    pr('  %-22s <- %s' % (g, ', '.join('%s %d' % kv for kv in wake[g].most_common(5))))
