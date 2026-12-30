"""How each busy game thread spends its time, and what waking it costs (12/24).
Per thread: running, running while the other half of its core is busy too, ready without a core, waiting. Wake-up delay (ready -> running) by the
idle depth the processor came out of. usage: py -3.11 -I thread_states.py <dump.txt> <proc.exe> <pack.pkl> [top=24]"""
import sys,collections,pickle,re
f,proc=sys.argv[1],sys.argv[2]+' ('; N=pickle.load(open(sys.argv[3],'rb'))['names']; top=int(sys.argv[4]) if len(sys.argv)>4 else 24
on={}; run=collections.Counter(); smt=collections.Counter(); rdy=collections.Counter(); nw=collections.Counter(); ready={}; last=None; t0=None
lat=collections.defaultdict(list); seg=collections.defaultdict(list); hdr=None; game=set(); busy=collections.Counter(); full=collections.Counter(); st={}
for l in open(f,encoding='utf-8',errors='replace'):
    s=l.lstrip()
    if s.startswith('ReadyThread,'):
        p=[x.strip() for x in s.split(',')]
        if len(p)>5 and p[1].isdigit() and p[5].isdigit() and proc in p[4]: ready[int(p[5])]=int(p[1])
        continue
    if not s.startswith('CSwitch,'): continue
    p=[x.strip() for x in s.split(',')]
    if not p[1].isdigit(): hdr={x.lower():i for i,x in enumerate(p)}; continue
    t=int(p[1]); c=int(p[hdr['cpu']]); new=int(p[3]) if p[3].isdigit() else 0; old=int(p[9]) if p[9].isdigit() else 0
    if last is not None and t>last:
        dt=t-last; b=[k for k,a in on.items() if a]; cores={k>>1 for k in b}; busy[len(cores)]+=dt; full[len(b)]+=dt
        for k in b:
            a=on[k]
            if a in game:
                run[a]+=dt
                if on.get(k^1): smt[a]+=dt
    last=t; t0=t0 or t
    if old in game and old in st: seg[old].append(t-st.pop(old))
    on[c]=new
    if new and proc in p[2]:
        game.add(new); st[new]=t
        if new in ready:
            d=t-ready.pop(new); nw[new]+=1; rdy[new]+=d
            cs=p[hdr['prevcstate']] if 'prevcstate' in hdr else '?'
            lat[('from idle C'+cs) if old==0 else 'took over a busy processor'].append(d)
S=last-t0; q=lambda v,x:sorted(v)[int((len(v)-1)*x)]
print('%.1f s; columns %s'%(S/1e6,','.join(hdr)))
print('processors busy: mean %.1f of 36; physical cores with work: mean %.1f of 18; all 18 at work %.0f%% of the time'%(sum(n*v for n,v in full.items())/S,sum(n*v for n,v in busy.items())/S,100*busy[18]/S))
print('\nwake-up delay by what the processor did before (us): count  p50  p90  p99  share of all delay'); T=sum(sum(v) for v in lat.values())
for k,v in sorted(lat.items(),key=lambda x:-sum(x[1])): print('  %-28s %8d %5d %5d %6d  %4.0f%%'%(k,len(v),q(v,.5),q(v,.9),q(v,.99),100*sum(v)/T))
print('\nthread                          run%  shared%  ready%  wait%  wakes/s  run p50 us  p90')
for t,v in run.most_common(top):
    g=seg[t]; print('%-7d %-22s %5.1f   %5.1f   %5.1f  %5.1f  %7.0f  %8d %6d'%(t,N.get(t,'?')[:22],100*v/S,100*smt[t]/v,100*rdy[t]/S,100-100*(v+rdy[t])/S,nw[t]/S*1e6,q(g,.5) if g else 0,q(g,.9) if g else 0))
