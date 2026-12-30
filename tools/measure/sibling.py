"""12/27: while a recording thread works, what runs on the other half of its core? (two threads of a core share it: each gets about 60%.) usage: sibling.py <pack.pkl> <from s> <to s> [more from to ...]"""
import sys,pickle,collections as C,numpy as np,bisect
D=pickle.load(open(sys.argv[1],'rb')); F,st,N=D['F'],D['st'],D['names']; has=np.array(['lpt_exec_task' in f for f in F]); T=C.Counter()
for t,x in D['sm']:
    s=st.get((t,x))
    if s and any(has[i] for i in s): T[x]+=1
rec={x for x,n in T.items() if n>1500}; print('recording threads:',sorted(rec)); run=C.defaultdict(list); on={}
for t,new,old,cpu,why in D['cs']:
    if cpu in on and on[cpu][1]!=0: run[cpu].append((on[cpu][0],t,on[cpu][1]))
    on[cpu]=(t,new)
def group(x):
    if x in rec: return 'another recorder'
    n=N.get(x)
    if n is None: return 'not the game'
    return n if n and n!='Unknown' else 'title, unnamed'
R=list(map(float,sys.argv[2:]))
for lo,hi in zip(R[::2],R[1::2]):
    lo*=1e6;hi*=1e6; tot=0; both=C.Counter(); hop=0; busy=0
    for cpu,v in run.items():
        w=run.get(cpu^1,[]); st_=[a[0] for a in w]
        for a,b,x in v:
            if b<lo or a>hi: continue
            busy+=b-a
            if x not in rec: continue
            tot+=b-a; hop+=1; i=max(0,bisect.bisect_right(st_,a)-1)
            while i<len(w) and w[i][0]<b:
                o=min(b,w[i][1])-max(a,w[i][0])
                if o>0: both[group(w[i][2])]+=o
                i+=1
    s=(hi-lo)/1e6; print('%.1f-%.1f s: recorders run %.0f ms a second on %d stretches a second; the machine %.1f threads busy; the other half of their core is busy %.0f%% of that time'%(lo/1e6,hi/1e6,tot/1e3/s,hop/s,busy/(hi-lo),100*sum(both.values())/tot))
    print('   by:',', '.join('%s %.0f%%'%(k,100*v/tot) for k,v in both.most_common(9)))
