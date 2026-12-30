"""Are the game's job workers all busy at once, and do they share a physical core with another busy thread? (12/23)
usage: xperf -i x.etl -a dumper | py -3.11 -I pool_share.py <proc.exe> <pack.pkl> <worker tids, comma separated>"""
import sys,collections,pickle,re
proc=sys.argv[1]+' ('; D=pickle.load(open(sys.argv[2],'rb')); N=D['names']; WK=[int(x) for x in sys.argv[3].split(',')]; W=set(WK)
cpu=None; on={}; t0=None; last=None; busy=collections.Counter(); share=collections.Counter(); who=collections.Counter(); allr=collections.Counter(); T=collections.Counter(); core=collections.Counter()
g=lambda t:(re.sub(r'[\s_#:-]*\d+$','',N[t]) or 'x') if N.get(t,'Unknown') not in ('Unknown','?') else 'game threads'
kind={}; hdr=None
for l in sys.stdin:
    s=l.lstrip()
    if not s.startswith('CSwitch,'): continue
    p=[x.strip() for x in s.split(',')]
    if not p[1].isdigit():
        hdr=p; cpu=next(i for i,x in enumerate(p) if x.upper()=='CPU'); continue
    t=int(p[1]); c=int(p[cpu]); new=int(p[3]) if p[3].isdigit() else 0
    if last is not None and t>last:
        dt=t-last; n=sum(1 for a in on.values() if a[0] in W); busy[n]+=dt; allr[sum(1 for a in on.values() if a[0])]+=dt
        for k,a in on.items():
            if a[0] in W:
                T['w']+=dt; b=on.get(k^1)
                if b and b[0]: share[a[0]]+=dt; T['s']+=dt; who[b[1]]+=dt
        core[sum(1 for k in range(0,36,2) if (on.get(k) or (0,))[0] or (on.get(k+1) or (0,))[0])]+=dt
    last=t; t0=t0 or t
    if new: kind.setdefault(new,g(new) if proc in p[2] else 'other: '+p[2].split(' (')[0])
    on[c]=(new,kind.get(new,'idle'))
S=last-t0
print('CPU column',cpu,hdr[cpu]); print('job workers running at once (share of time):',' '.join('%d:%.0f%%'%(n,100*v/S) for n,v in sorted(busy.items())))
print('logical CPUs busy: mean %.1f; physical cores with work: mean %.1f; all 18 in use %.0f%% of the time'%(sum(n*v for n,v in allr.items())/S,sum(n*v for n,v in core.items())/S,100*core[18]/S))
print('a worker shares its core with another running thread %.0f%% of its running time; with:'%(100*T['s']/T['w']))
for k,v in who.most_common(14): print('  %5.1f%%  %s'%(100*v/T['w'],k))
