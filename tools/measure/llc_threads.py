# Per-thread DRAM traffic from an xperf trace with "-pmc LLCMisses,LLCReference CSWITCH":
# each Pmc event comes right before the CSwitch with the same timestamp and holds that
# CPU's running counts; the difference from the CPU's previous ones belongs to the run
# that switch ends (the thread switched out).
# Usage: llc_threads.py dumper.txt [proc-substring]
import sys, collections, re
path = sys.argv[1]; want = sys.argv[2] if len(sys.argv) > 2 else 'victory.exe'
by = collections.Counter(); refs = collections.Counter(); last = {}
names = {}
held = None          # (ts, misses, refs) of the Pmc waiting for its CSwitch
t0 = t1 = None
for line in open(path, errors='replace'):
    s = line.lstrip()
    if s.startswith('Pmc,'):
        p = [x.strip() for x in s.split(',')]
        try:
            held = (int(p[1]), int(p[3]), int(p[4]))
        except (ValueError, IndexError):
            held = None
    elif s.startswith(('T-DCStart,', 'T-Start,')):
        p = [x.strip() for x in s.split(',')]
        try:
            nm = p[-1].strip('"'); tid = int(p[3])
            names[tid] = re.sub(r'-\d+$', '', nm) if nm != 'Unknown' else 'unnamed'
        except (ValueError, IndexError):
            pass
    elif s.startswith('CSwitch,'):
        p = [x.strip() for x in s.split(',')]
        try:
            ts = int(p[1]); old_proc = p[8]; old_tid = int(p[9]); cpu = int(p[16])
        except (ValueError, IndexError):
            continue
        t0 = ts if t0 is None else t0; t1 = ts
        if held and held[0] == ts:
            if cpu in last:
                dm, dr = held[1] - last[cpu][0], held[2] - last[cpu][1]
                if 0 <= dm < 1 << 32:
                    by[(old_proc, old_tid)] += dm; refs[(old_proc, old_tid)] += max(dr, 0)
            last[cpu] = (held[1], held[2])
        held = None
secs = (t1 - t0) / 1e6 if t0 is not None else 0
tot = sum(by.values())
print(f'trace {secs:.1f} s; all processes {tot*64/1e9/secs:.2f} GB/s of LLC misses (x64 B: DRAM reads incl. read-for-ownership; not streaming or written-back bytes)')
procs = collections.Counter()
for (proc, tid), m in by.items(): procs[proc.split('(')[0].strip()] += m
for proc, m in procs.most_common(6): print(f'  {proc:30s} {m*64/1e9/secs:6.2f} GB/s')
groups = collections.Counter(); gn = collections.Counter()
for (proc, tid), m in by.items():
    if want in proc: groups[names.get(tid, 'unnamed')] += m; gn[names.get(tid, 'unnamed')] += 1
print(f'{want} by thread name:')
for g, m in groups.most_common(15): print(f'  {g:26s} x{gn[g]:<3d} {m*64/1e9/secs:6.2f} GB/s')
print(f'threads of {want}:')
for (proc, tid), m in sorted(by.items(), key=lambda kv: -kv[1]):
    if want in proc and m*64/1e9/secs > 0.02:
        print(f'  tid {tid:6d} {names.get(tid, "unnamed"):24s} {m*64/1e9/secs:6.2f} GB/s  miss rate {m/max(refs[(proc,tid)],1):.0%}')
