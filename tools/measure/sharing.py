# who sits beside whom on a core, and how often a whole core was free at that moment. usage: sharing.py <pkl> [from] [to]
import pickle,sys,collections as C
D=pickle.load(open(sys.argv[1],'rb')); A,B=[float(v)*1e6 for v in (sys.argv[2:4] or ('2','15'))]; F,st,N=D['F'],D['st'],D['names']
job={i for i,f in enumerate(F) if f.endswith('0x00007fff991ec3c2') or 'job_own' in f}; rec={i for i,f in enumerate(F) if 'Recorder::' in f or 'hooks::draw' in f}
w=C.Counter(); r=C.Counter()
for (t,y),s in st.items():
    if A<=t<=B:
        if any(i in job for i in s[:8]): w[y]+=1
        if any(i in rec for i in s): r[y]+=1
W={y for y,k in w.items() if k>50}; R={y for y,k in r.items() if k>150}-W
def k(y): return 'worker' if y in W else 'recorder' if y in R else 'other of the game' if y in N else 'not the game'
E=sorted((t,a,c) for t,a,b,c,_ in D['cs'] if A<=t<=B); on=[0]*36; last=A; P=C.Counter(); free=C.Counter(); tot=C.Counter()
for t,a,c in E:
    d=t-last
    if d:
        f=sum(1 for i in range(18) if not on[2*i] and not on[2*i+1])
        for i in range(18):
            x,y=on[2*i],on[2*i+1]
            if x: tot[k(x)]+=d
            if y: tot[k(y)]+=d
            if x and y: q=tuple(sorted((k(x),k(y)))); P[q]+=d; free[q]+=d*(f>0)
        last=t
    if 0<=c<36: on[c]=a
T=B-A
print('running at once:',{a:round(b/T,1) for a,b in tot.items()})
for q,v in P.most_common(10): print('%-40s %.2f pairs at a time, %2.0f%% of it while a whole core stood free'%(' + '.join(q),v/T,100*free[q]/v))
