"""What one thread spends inside chosen functions over a whole recording: running (samples) and asleep (12/26).
usage: thread_in.py <...-dxg.gz> <pack.pkl> <thread text> <regex> [regex ...]"""
import sys,re
A=sys.argv; src=open(__file__.replace('thread_in.py','gpu_holes.py'),encoding='utf-8').read()
sys.argv=[A[0],A[1],A[2],'0','99']; exec(src[:src.index("for d,a,b,q,th in H[:rows]:")])
for tid in [t for t,x in N.items() if A[3] in (x or '')]:
    e=ev[tid]
    if len(e)<50: continue
    run=0; sl=[]; last=None; on=None
    for t,k in e:
        if k:
            if last is not None: sl.append((t-last,last,t))
            on=t
        else:
            if on is not None: run+=t-on
            on=None; last=t
    S=sm[tid]; u=run/1e3/n/max(1,len(S)); print('%s: runs %.2f ms a frame, sleeps %.2f'%(N[tid],run/1e3/n,sum(x[0] for x in sl)/1e3/n))
    for rx in A[4:]:
        R=re.compile(rx); hit=lambda t:any(R.search(FN[y]) for y in st.get((t,tid)) or ())
        r=sum(map(hit,S))*u; z=sorted(((d,a) for d,a,b in sl if hit(b)),reverse=True); T=sum(d for d,_ in z)/1e3
        print('  %-34s runs %.3f, asleep %.3f ms a frame (%d x, longest %s ms)'%(rx[:34],r,T/n,len(z),[round(d/1e3,1) for d,_ in z[:7]]))
        L=C.Counter()
        for d,a,b in sl:
            if hit(b): L[' < '.join(FN[y][-60:] for y in (st.get((b,tid)) or ())[:14] if not FN[y].startswith('ntoskrnl'))[:260]]+=d
        for k,v in L.most_common(2): print('       %.3f  %s'%(v/1e3/n,k))
