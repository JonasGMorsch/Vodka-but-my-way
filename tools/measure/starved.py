"""What runs while the title's job workers find their queue empty (12/25): moments with at most K of its workers on a job, by who else runs then, what the
job(s) still running are, and what starts right after (the job whose end or push brings the width back). usage: starved.py <title image> <pack> [K=3] [rows=16]"""
import sys,bisect,re,struct,collections as Co
K=int(sys.argv[3]) if len(sys.argv)>3 else 3; ROWS=int(sys.argv[4]) if len(sys.argv)>4 else 16
src=open(__file__.replace('starved.py','loop_chain.py'),encoding='utf-8').read(); a=src.index("print('%.1f s walked"); src=src[:a].replace("replace('loop_chain.py'","replace('starved.py'"); sys.argv=sys.argv[:3]+['5']; exec(src)
SEM='T:221c1f0'
Wk=Co.Counter()
for (t,tid),v in st.items():
    if any(nm[f]==SEM for f in v[-9:]): Wk[tid]+=1
wk={t for t,c in Wk.items() if c>300}
# on-CPU intervals of every thread
on={}; ev=[]; iv=Co.defaultdict(list)
for c in D['cs']:
    t,new,old=c[0],c[1],c[2]
    if old in on: s=on.pop(old); iv[old].append((s,t))
    on[new]=t
for t in wk:
    for s,e in iv[t]: ev+= [(s,1),(e,-1)]
ev.sort(); w=0; last=None; hist=Co.Counter(); low=[]
for t,d in ev:
    if last is not None:
        hist[w]+=t-last
        if w<=K and t-last>0:
            if low and low[-1][1]==last: low[-1]=(low[-1][0],t)
            else: low.append((last,t))
    w+=d; last=t
tot=sum(hist.values()); print('workers of the title: %d. running at once (share of time): '%len(wk)+' '.join('%d:%.0f%%'%(k,100*v/tot) for k,v in sorted(hist.items())))
T=sum(e-s for s,e in low); print('at most %d: %.1f%% of the time, %d stretches, %.0f us each'%(K,100*T/tot,len(low),T/max(1,len(low))))
L=[s for s,_ in low]
def inlow(t):
    i=bisect.bisect_right(L,t)-1
    return i>=0 and t<low[i][1]
who=Co.Counter()
for tid,x in iv.items():
    for s,e in x:
        i=max(0,bisect.bisect_right(L,s)-1)
        while i<len(low) and low[i][0]<e:
            o=min(e,low[i][1])-max(s,low[i][0])
            if o>0: who[tid]+=o
            i+=1
print('\nrunning during those moments, share of them:')
for t,o in who.most_common(ROWS): print('  %5.1f%%  %s%s'%(100*o/T,N.get(t,t) if N.get(t)!='Unknown' else 'Unknown %d'%t,' (worker)' if t in wk else ''))
job=Co.Counter(); leaf=Co.Counter(); oth=Co.Counter(); n=0
sm=set(D['sm'])
for k in D['sm']:
    v=st.get(k)
    if not v or not inlow(k[0]): continue
    f=[nm[x] for x in v]; n+=1
    if k[1] in wk:
        i=next((i for i in range(len(f)-1,-1,-1) if f[i]==SEM),None)
        if i is None: i=len(f)
        T_=[x for x in f[:i] if x.startswith('T:')]
        job[' < '.join(reversed(T_[-4:]))]+=1
    elif any(x.startswith('T:') for x in f):
        T_=[x for x in f if x.startswith('T:')]; oth['%s: %s'%(N.get(k[1],k[1]),' > '.join(reversed(T_[-7:])))]+=1
print('\nsamples then: %d. jobs of the workers (outermost first):'%n)
for a_,c in job.most_common(ROWS): print('  %5.1f%%  %s'%(100*c/n,a_))
print('\nother threads in title code then:')
for a_,c in oth.most_common(ROWS): print('  %5.1f%%  %s'%(100*c/n,a_[:200]))
