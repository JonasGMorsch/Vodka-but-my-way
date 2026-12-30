"""12/27: what fills the time between two recording waves: the chain of who woke whom, from the first pass of a wave back to the end of the one before, summed by thread and function.
usage: gap_chain.py <pack.pkl> [from s] [to s]"""
import sys,pickle,re,bisect,collections as C,numpy as np
D=pickle.load(open(sys.argv[1],'rb')); lo=float(sys.argv[2])*1e6 if len(sys.argv)>2 else 0; hi=float(sys.argv[3])*1e6 if len(sys.argv)>3 else 1e18
F,st,N=D['F'],D['st'],D['names']; has=np.array(['lpt_exec_task' in f for f in F]); sm=C.defaultdict(list); T=[]
for t,x in D['sm']:
    sm[x].append(t); s=st.get((t,x))
    if s and any(has[i] for i in s): T.append((t,x))
T.sort(); workers={x for x,n in C.Counter(x for _,x in T).items() if n>200}; W=[]
for t,x in T:
    if x not in workers: continue
    if W and t-W[-1][1]<1800: W[-1][1]=t; W[-1][2].add(x)
    else: W.append([t,t,{x}])
W=[w for w in W if len(w[2])>=5]; sw=C.defaultdict(list); rd=C.defaultdict(list)
for t,new,old,cpu,why in D['cs']: sw[new].append((t,1,None)); sw[old].append((t,0,why))
for r in D['rd']: rd[r[2]].append((r[0],r[1]))
def short(f):
    f=f.split('!')[0][:12]+'!'+f.split('!')[-1]; q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return re.sub(r'larp-134-v6.!(hustler_pc|vodka|larp_\w+)?(::)?(render::)?','',f)[-62:]
def name(x,a,b):
    c=C.Counter()
    for t in sm[x][bisect.bisect_left(sm[x],a):bisect.bisect_right(sm[x],b)]:
        s=[short(F[i]) for i in st.get((t,x)) or []]; s=[f for f in s if not re.search(r'^(nt|ntdll|KERNEL|kernel|Unknown|std|core|alloc)|BaseThread|title_start',f)]; c[' < '.join(s[:3]) or 'title']+=1
    return c
Z=C.defaultdict(list);TH=C.defaultdict(C.Counter);R=C.Counter();K=C.Counter();gaps=[];who=C.Counter()
for a,b in zip(W,W[1:]):
    if not lo<=b[0]<=hi or not 3e3<b[0]-a[1]<4e4: continue
    # the real start: the first worker switched in before its first sample
    first=min(b[2],key=lambda x:next((t for t in sm[x] if t>=b[0]-10),1e18)); e=sw[first]; i=bisect.bisect_right(e,(b[0]+1,0,''))-1
    while i>=0 and not e[i][1]: i-=1
    t=e[i][0]; x=first; A=a[1]; gaps.append((t-A)/1e3); guard=0; chain=[]
    while t>A and guard<300:
        guard+=1; e=sw[x]; i=bisect.bisect_left(e,(t+1,-1,''))-1
        while i>=0 and e[i][0]>t: i-=1
        if i<0: break
        at,isin,why=e[i]
        if isin and at<t: s=max(at,A); chain.append((s,t,x)); t=at
        # why it did not run before
        j=bisect.bisect_left(e,(t,-1,''))-1
        while j>=0 and e[j][1]: j-=1
        if j<0: break
        off,_,why=e[j]; r=[q for q in rd[x] if off<=q[0]<=t+3]
        if r and why=='Waiting':
            rt,w=r[-1]; R['(ready, waits for a core)']+=t-max(rt,A)
            if w in (0,x) or w not in N:
                R['(woken by the card, a timer or another process)']+=max(0,rt-max(off,A)); q=[short(F[i]) for i in st.get((e[i][0],x)) or st.get((off,x)) or []]
                Z[x,' < '.join(f for f in q if not re.search(r'^(nt|ntdll|KERNEL|kernel)',f))[:230]].append(((rt-max(off,A))/1e3,(max(off,A)-A)/1e3)); t=off
            else: t=rt; x=w
        else: R['(off: %s)'%why]+=max(0,t-max(off,A)); t=off
    for s,t,x in chain:
        c=name(x,s,t); tot=sum(c.values()) or 1; who[N.get(x) or x]+=t-s; TH[x]['ms']+=t-s
        for k,v in c.items(): TH[x][k]+=(t-s)*v/tot
        if not c: R['(too short for a sample)']+=t-s
        for k,v in c.items(): R[k]+=(t-s)*v/tot
n=len(gaps); print(len(W),'waves;',n,'gaps of',np.mean(gaps).round(1),'ms; threads on the chain (ms a gap):',[(k,round(v/n/1e3,2)) for k,v in who.most_common(7)])
for k,v in R.most_common(30): print('  %5.2f ms %s'%(v/n/1e3,k))

print('waits that something outside ended: ms a gap, times, middle length, middle begin behind the wave')
for (x,k),v in sorted(Z.items(),key=lambda z:-sum(q[0] for q in z[1]))[:8]: print('  %5.2f %4d %5.1f %5.1f  thread %d %s'%(sum(q[0] for q in v)/n,len(v),np.median([q[0] for q in v]),np.median([q[1] for q in v]),x,k))
print('threads:')
for x,c in sorted(TH.items(),key=lambda z:-z[1]['ms'])[:9]: print('  %5.2f ms %s %d: %s'%(c['ms']/n/1e3,N.get(x),x,'; '.join('%.2f %s'%(v/n/1e3,k[:75]) for k,v in c.most_common(5)[1:])))
