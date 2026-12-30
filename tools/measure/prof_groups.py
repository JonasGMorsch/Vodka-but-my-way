"""Profiled drives (prof_at_flight.ps1) by setting: CPU ms a frame by module, by our function, and Windows' core interrupts (12/24-25).
Seconds in which Windows moved memory about (core interrupts over 5 ms a frame, and the seconds beside them) are left out of all of it
and named per drive: such a burst costs 30 ms a frame and falls on any drive by chance.
usage: py -3.11 -I prof_groups.py <vodka.exe with pdb> <base setting> <rows> <label:fps> ..."""
import sys,collections as C
from concurrent.futures import ProcessPoolExecutor
sys.path.insert(0,'@WORK@/victory-cache/scripts')
import top_fn
top_fn.exe=sys.argv[1] if len(sys.argv)>1 else ''
X='@WORK@/victory-cache/xperf/%s-prof.txt'
IPI=((0x3b7160,0x3b7700),(0x6c1c00,0x6c1c46))  # KiIpiProcessRequests, its interrupt (ntoskrnl 21A72870; other Windows build: look up again)
def one(a):
    l,fps=a.rsplit(':',1); base=ours=None; t0=0; last={}; D=C.Counter(); A=C.defaultdict(C.Counter); M=C.defaultdict(C.Counter); I=C.Counter(); K=[]
    for t in open(X%l,errors='replace'):
        h=t[:40]
        if 'I-DCStart' in h or 'ImageId' in h:
            if base is None and 'system32\\ntoskrnl' in t: base=int(t.split(',')[3],16)
            if ours is None and 'larp-134-v6.exe"' in t: ours=int(top_fn.re.search(r'\),\s*(0x[0-9a-f]+)',t)[1],16)
        elif 'SampledProfile' in h:
            q=t.split(',',8)
            if not q[1].strip().isdigit(): continue
            x=int(q[1]); t0=t0 or x; c=q[5]; D[round((x-last.get(c,x))/50)]+=1; last[c]=x  # gaps between a processor's samples, in 50 us
            if top_fn.P not in q[2]: continue
            s=(x-t0)//1000000; r=int(q[4],16); m=(q[7] if len(q)>7 else '?').strip().split('!')[0].strip('"'); M[s][m]+=1
            if m=='larp-134-v6.exe': A[s][r]+=1
            elif m=='ntoskrnl.exe': K.append((s,r))
    for s,r in K: I[s]+=any(a<=r-base<b for a,b in IPI)
    ms=min((.25,.5,1.),key=lambda v:abs(v-.05*max((k for k in D if k>2),key=D.get))); f=float(fps);  # the sampling step, read from the gaps (12/25: a left-over helper had put it back to 1 ms)
    S=sorted(M)[:-1]; hot={s for s in S if I[s]*ms/f>5}; hot|={s+d for s in hot for d in(-1,1)}; S=[s for s in S if s not in hot]; w=ms/(len(S)*f)
    mm,aa=C.Counter(),C.Counter()
    for s in S: mm.update(M[s]); aa.update(A[s])
    mm['(whole game)']=sum(mm.values()); mm['(core interrupts, in ntoskrnl)']=sum(I[s] for s in S)
    U=list(aa); F=C.Counter()
    for r,n in zip(U,top_fn.names([r-ours for r in U])): F[top_fn.short(n)]+=aa[r]
    if ms!=.25: print(l,'sampled each',ms,'ms')
    return l.split('-')[-1],{k:v*w for k,v in mm.items()},{k:v*w for k,v in F.items()},(l,sorted(hot))
if __name__=='__main__':
    b,rows=sys.argv[2],int(sys.argv[3])
    with ProcessPoolExecutor(6) as p: R=list(p.map(one,sys.argv[4:]))
    print('seconds left out for a burst:',[r[3] for r in R if r[3][1]] or 'none')
    S=[b]+sorted({r[0] for r in R}-{b}); mean=lambda s,i,k:(lambda v:sum(v)/len(v))([r[i].get(k,0) for r in R if r[0]==s])
    spread=lambda i,k:max(max(v)-min(v) for v in ([r[i].get(k,0) for r in R if r[0]==s] for s in S))
    for i,n in ((1,16),(2,rows)):
        K={k for r in R for k in r[i]}; T=sorted(K,key=lambda k:-max(abs(mean(s,i,k)-mean(b,i,k)) for s in S))[:n]
        print('%8s'%b,*('%8s'%s for s in S[1:]),'  spread within a setting')
        for k in T: print('%8.2f'%mean(b,i,k),*('%+8.2f'%(mean(s,i,k)-mean(b,i,k)) for s in S[1:]),'  %5.2f  %s'%(spread(i,k),k))
