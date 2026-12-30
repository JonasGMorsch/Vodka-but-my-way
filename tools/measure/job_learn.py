"""Would a rule learned live find the late jobs (12/25)? Learns from the last L turns which kinds are on the chain (hits against how often they run), then
looks at the next turn: share of the chain's lateness ('others went first') on kinds called urgent, and how much of all job time those kinds are.
usage: job_learn.py <jobs.bin> [...]"""
import sys
base_src=open(__file__.replace('job_learn.py','job_order.py'),encoding='utf-8').read()
for path in sys.argv[1:]:
    print('\n'+path); sys.argv=['x',path]; g={'__file__':__file__.replace('job_learn.py','job_order.py')}
    import io,contextlib
    with contextlib.redirect_stdout(io.StringIO()): exec(base_src,g)
    S,sf,q,nm,CH,us,bisect,Co,R,W,main,hz=[g[k] for k in('S','sf','q','nm','CH','us','bisect','Co','R','W','main','hz')]
    turns=sorted(int(r[0]) for r in W if int(r[6])==main and int(r[3])-g['base']==0x6c539a)
    T=lambda t:bisect.bisect_right(turns,t)-1; n=len(turns)
    ks=[nm(r) for r in S]; dur=[int(r[1])-int(r[0]) for r in S]; tt=[T(int(t)) for t in sf]
    runs=[Co.Counter() for _ in range(n+1)]; time=[Co.Counter() for _ in range(n+1)]
    for k,d,t in zip(ks,dur,tt): runs[t][k]+=1; time[t][k]+=d
    hits=[Co.Counter() for _ in range(n+1)]; late=[Co.Counter() for _ in range(n+1)]
    for a,b,cur,k in CH:
        t=T(a); 
        if t<0: continue
        x=nm(cur); hits[t][x]+=1
        i=bisect.bisect_right(sf,a); j=bisect.bisect_left(sf,b); cq=int(cur[5])>>8&255; m=next((x_ for x_ in range(i,j) if q[x_]==cq),None)
        if m is not None: late[t][x]+=b-int(sf[m])
    for L in(20,60):
        for th in(.02,.05,.1,.2,.4):
            cov=tot=ut=at=0; H=Co.Counter(); N_=Co.Counter(); nk=0
            for t in range(n):
                if t>=L:
                    U={k for k,h in H.items() if h>=2 and h/max(1,N_[k])>=th}; nk+=len(U)
                    cov+=sum(v for k,v in late[t].items() if k in U); tot+=sum(late[t].values()); ut+=sum(v for k,v in time[t].items() if k in U); at+=sum(time[t].values())
                H+=hits[t]; N_+=runs[t]
                if t>=L: H.subtract(hits[t-L]); N_.subtract(runs[t-L])
            print('  learned over %2d turns, on the chain at least %3.0f%% of the runs: %3d kinds, %4.1f%% of the lateness, %4.1f%% of all job time'%(L,100*th,nk/max(1,n-L),100*cov/max(1,tot),100*ut/max(1,at)))
