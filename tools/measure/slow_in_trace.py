"""The slow frames of a drive inside its trace (12/26): what the submitting threads run and wait for, against ordinary frames.
usage: slow_in_trace.py <pack with t0> <victory.log> [ms] [thread name regex]"""
import pickle,re,sys,bisect,collections as C
from datetime import datetime,timezone
D=pickle.load(open(sys.argv[1],'rb')); t0=D['t0']; lim=float(sys.argv[3]) if len(sys.argv)>3 else 38; T=re.compile(sys.argv[4] if len(sys.argv)>4 else r'submit')
F,st,cs,N=D['F'],D['st'],D['cs'],D['names']; lo,hi=min(c[0] for c in cs),max(c[0] for c in cs)
H=[]
for l in open(sys.argv[2],encoding='utf-8',errors='replace'):
    if 'hitch: frame interval' in l:
        d={k:float(v) for k,v in re.findall(r'(\w+)=([\d.]+)',l)}; e=(datetime.strptime(l[:26],'%Y-%m-%dT%H:%M:%S.%f').replace(tzinfo=timezone.utc).timestamp()*1000-t0)*1000
        if lo<e-d['dt_ms']*1000 and e<hi: H.append((e-d['dt_ms']*1000,e,d))
slow=[h for h in H if h[2]['dt_ms']>lim]; print(len(H),'frames over the log\'s limit in the trace,',len(slow),'over',lim,'ms')
tids=[t for t,n in N.items() if T.search(n or '')]; print('threads',[N[t] for t in tids])
g=lambda x:('' if F[x].startswith('larp-134') else F[x].split('!')[0][:10]+'!')+re.sub(r'<.*','',F[x].split('!',1)[-1])[:70]
# running time and waits of each thread
ev=C.defaultdict(list)
for c in cs: ev[c[1]].append((c[0],1,c)); ev[c[2]].append((c[0],0,c))
def look(tid,a,b):
    run=0; w=C.Counter(); on=None; off=None; v=ev[tid]; i=bisect.bisect_left(v,(a,)); 
    # state at a
    if i and v[i-1][1]==1: on=a
    elif i: off=(a,v[i-1][0])
    for t,k,c in v[i:]:
        if t>b: break
        if k: 
            if off: s=st.get((t,tid)); w[' < '.join(g(x) for x in (s or ())[:9] if not F[x].startswith(('ntos','ntdll','KERNELBASE'))) or '?']+=t-off[0]
            off=None; on=t
        else:
            if on is not None: run+=t-on
            on=None; off=(t,t)
    if on is not None: run+=b-on
    return run,w
sm=C.defaultdict(list)
for k in D['sm']: sm[k[1]].append(k)
for tid in tids:
    print(f'\n== {N[tid]}')
    norm=C.Counter(); n=0; hot=C.Counter(); runs=[]
    for a,b,d in slow:
        r,w=look(tid,a,b); runs.append((d['dt_ms'],d['prep_ms'],r/1000,sum(w.values())/1000)); 
        for k,x in w.items(): hot['WAIT '+k[:230]]+=x/1000
        for k in sm[tid]:
            if a<=k[0]<b and st.get(k): 
                for x in {g(y) for y in st[k]}: hot[x]+=1
    print('slow frames (dt, prep, thread ran, waited):',[tuple(round(x,1) for x in r) for r in runs][:12])
    tot=sum(b-a for a,b,_ in slow)/1000; allw=(hi-lo)/1000
    for k in sm[tid]:
        if st.get(k):
            for x in {g(y) for y in st[k]}: norm[x]+=1
    print('ms in the slow frames (of %.0f), and in as long a stretch of the whole trace'%tot)
    for k,x in hot.most_common(60):
        if k.startswith('WAIT'): 
            if x>4: print(f'{x:8.1f}          {k}')
        elif x>3 and not re.match(r'(ntdll|KERNEL|ntos|BaseThread|core::ops|std::|alloc::)',k): print(f'{x:8.1f} {norm[k]*tot/allw:8.1f} {k}')
