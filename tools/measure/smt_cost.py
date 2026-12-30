"""12/27: what a busy second thread on the same core costs: instructions a cycle of the game's threads, apart by whether the other hardware thread of the core ran something
at that moment. From pmc_sample.ps1's trace (needs CSWITCH in it). usage: smt_cost.py <trace.etl> <fps> [exe]"""
import sys,subprocess,collections as C
X='C:/Program Files (x86)/Windows Kits/10/Windows Performance Toolkit/xperf.exe'; etl=sys.argv[1]; fps=float(sys.argv[2]); exe=sys.argv[3] if len(sys.argv)>3 else 'larp-134-v6.exe'
PER={'InstructionRetired':1000003,'TotalCycles':1000003,'LLCMisses':20011}
p=subprocess.Popen([X,'-i',etl,'-a','dumper'],stdout=subprocess.PIPE,text=True,errors='replace')
on=[None]*36; seen=[0]*36; N=C.defaultdict(C.Counter); T=C.defaultdict(lambda:C.defaultdict(C.Counter)); head={}; t0=t1=None; un=0; other=C.Counter()
for l in p.stdout:
    k=l[:28].strip().rstrip(',').split(',')[0].strip()
    if k=='CSwitch':
        f=[x.strip() for x in l.split(',')]
        if f[1]=='TimeStamp': head={n:i for i,n in enumerate(f)}; continue
        cpu=int(f[head.get('CPU',16)]); new=f[head.get('New Process Name ( PID)',2)]; on[cpu]=None if new.startswith('Idle') or '(   0)' in new else new; seen[cpu]=1
    elif k=='PmcInterrupt':
        f=[x.strip() for x in l.split(',')]
        if f[1]=='TimeStamp': ph={n:i for i,n in enumerate(f)}; print(ph); continue
        s=f[-2]
        if s not in PER or exe not in f[2]: continue
        t=int(f[1]); t0=t if t0 is None else t0; t1=t; cpu=int(f[ph.get('CPU',5)]) if ph.get('CPU') else int(f[5])
        if not seen[cpu^1]: un+=1; continue
        b='both' if on[cpu^1] else 'alone'; N[b][s]+=PER[s]; T[f[3]][b][s]+=PER[s]
fr=(t1-t0)/1e6*fps; print('%.1f s; %d samples before the first switch left out'%((t1-t0)/1e6,un))
for b,c in N.items(): print('%-6s %6.1f ms a frame  %.3f instructions a cycle  %.1f RAM misses per 1000'%(b,c['TotalCycles']/2.3e9*1000/fr,c['InstructionRetired']/c['TotalCycles'],1000*c['LLCMisses']/c['InstructionRetired']))
a,b=[N[k]['InstructionRetired']/N[k]['TotalCycles'] for k in ('alone','both')]; print('a thread beside a busy one runs at %.0f%% of its speed alone; the core as a whole does %.2f times the work'%(100*b/a,2*b/a))
print('by thread (busiest):')
for t,d in sorted(T.items(),key=lambda x:-sum(c['TotalCycles'] for c in x[1].values()))[:20]:
    q=lambda k:d[k]['InstructionRetired']/d[k]['TotalCycles'] if d[k]['TotalCycles'] else 0
    al=sum(c['TotalCycles'] for c in d.values()); print('  %-8s %5.1f ms a frame, beside a busy one %2.0f%%: %.2f -> %.2f'%(t,al/2.3e9*1000/fr,100*d['both']['TotalCycles']/al,q('alone'),q('both')))
