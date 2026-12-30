"""What each long wait of the title's main thread waits for (12/25): from its end back through who woke whom to its beginning, the time by the job (function
the worker calls, and the one or two under it) that ran there. usage: join_chain.py <title image> <pack> <place regex> [rows=18]"""
import sys
PL=sys.argv[3]; ROWX=int(sys.argv[4]) if len(sys.argv)>4 else 18
sys.argv=sys.argv[:3]
src=open(__file__.replace('join_chain.py','starved.py'),encoding='utf-8').read()
exec(src[:src.index("ev.sort(); w=0;")].replace("K=int(sys.argv[3]) if len(sys.argv)>3 else 3; ROWS=int(sys.argv[4]) if len(sys.argv)>4 else 16","").replace("replace('starved.py'","replace('join_chain.py'"))
main=next(t for t in N if N[t]=='title-main'); pl=re.compile(PL)
Rd=Co.defaultdict(list)
for x in D['rd']: Rd[x[2]].append((x[0],x[1]))
for v in Rd.values(): v.sort()
S=Co.defaultdict(list)
for k in D['sm']: S[k[1]].append(k[0])
for v in S.values(): v.sort()
ivs={t:[s for s,_ in x] for t,x in iv.items()}
W=[]; out=None
for c in D['cs']:
    if c[1]==main and out is not None:
        v=st.get((c[0],main)); 
        if v and pl.search(' < '.join([nm[x] for x in v if nm[x].startswith('T:')][:5])): W.append((out,c[0]))
        out=None
    if c[2]==main: out=c[0]
W=[w for w in W if w[1]-w[0]>200]
def rt(v):
    f=[nm[x] for x in v]; i=next((i for i in range(len(f)-1,-1,-1) if f[i]==SEM),None)
    T_=[x for x in (f if i is None else f[:i]) if x.startswith('T:')]
    return ('' if i is not None else 'not a worker: ')+' > '.join(reversed(T_[-3:]))
C=Co.Counter(); H=0; wait=Co.Counter(); tot_=0; runs=0; last=Co.Counter(); hop=[]
for s,e in W:
    t=e; cur=main; tot_+=e-s; first=True; g=0
    while t>s and g<400:
        g+=1; r=Rd.get(cur,[]); i=bisect.bisect_right(r,(t,1<<40))-1
        if i<0: wait['?']+=t-s; break
        tr,by=r[i]
        if tr<s: tr=s
        wait['woken until running']+=t-tr
        if tr<=s: break
        x=iv.get(by,[]); j=bisect.bisect_right(ivs.get(by,[]),tr)-1
        if j<0 or x[j][1]<tr-50: wait['from outside']+=tr-s; break
        a_=max(s,x[j][0]); runs+=tr-a_; hop.append(tr-a_)
        q=S[by]; n1=bisect.bisect_left(q,a_); n2=bisect.bisect_right(q,tr)
        if n2>n1:
            for y in q[n1:n2]: C[rt(st[(y,by)]) if (y,by) in st else '?']+=(tr-a_)/(n2-n1)
            if first: last[rt(st[(q[n2-1],by)]) if (q[n2-1],by) in st else '?']+=1
        else: C['(too short for a sample)']+=tr-a_
        first=False; t=x[j][0]; cur=by
n=max(1,len(W)); print('%s: %d waits, %.2f ms each; on the chain: running %.2f, woken until running %.2f; hand-overs %.1f, a run %.0f us'%(PL,n,tot_/1e3/n,runs/1e3/n,wait['woken until running']/1e3/n,len(hop)/n,sum(hop)/max(1,len(hop))))
for a_,c in C.most_common(ROWX): print('  %6.2f ms  %s'%(c/1e3/n,a_[:150]))
