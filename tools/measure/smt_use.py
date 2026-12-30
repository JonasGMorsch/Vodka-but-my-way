# how threads spread over the cores and their second threads, and whether anybody who is ready has to wait. usage: smt_use.py <pkl> [from s] [to s]
import pickle,sys,collections as C
D=pickle.load(open(sys.argv[1],'rb')); cs,rd,names=D['cs'],D['rd'],D['names']; t0=min(c[0] for c in cs); a,b=[t0+float(x)*1e6 for x in (sys.argv[2:4] or ('0','1e9'))]
cs=sorted(c for c in cs if a<=c[0]<b); T=cs[-1][0]-cs[0][0]; print('ready events look like',rd[:2]); N=36; on=[0]*N; last=cs[0][0]; how=C.Counter(); act=C.Counter(); alone=[0]*N; two=0; one=0; none=0; busy=[0]*N
for t,new,old,cpu,st in cs:
    d=t-last
    if d:
        r=[x!=0 for x in on]; p=sum(r); act[p]+=d; pairs=[(r[2*i],r[2*i+1]) for i in range(18)]; k=sum(x+y for x,y in pairs)
        two+=d*sum(x and y for x,y in pairs); one+=d*sum(x!=y for x,y in pairs); none+=d*sum(not x and not y for x,y in pairs)
        for i in range(N): busy[i]+=d*r[i]
        last=t
    if cpu<N: on[cpu]=new
print('of a core, %% of the time: both threads busy %.0f, one %.0f, none %.0f'%tuple(100*x/T/18 for x in (two,one,none)))
print('busy, first threads %.0f%%, second %.0f%%'%(100*sum(busy[::2])/T/18,100*sum(busy[1::2])/T/18)); m=sum(k*v for k,v in act.items())/T; c=0; q=[]
for k in sorted(act):
    c+=act[k]; q.append((k,c/T))
print('threads running at once: mean %.1f; '%m+', '.join('%d%% of the time <= %d'%(p,next(k for k,x in q if x>=p/100)) for p in (10,50,90,99))); print('at 36 of 36: %.2f%% of the time'%(100*act[36]/T))
# ready until it runs
R={}; W=[]; ev=sorted([(r[0],0,r) for r in rd if a<=r[0]<b]+[(c[0],1,c) for c in cs],key=lambda x:(x[0],x[1]))
for t,k,e in ev:
    if k==0:
        for x in e[1:]:
            if isinstance(x,int) and x in names: R[x]=t   # the thread made ready (ours)
    else:
        if e[1] in R: W.append((t-R.pop(e[1]),e[1]))
        if e[4] in('Standby','Ready','Running','DeferredReady') and e[2] in names: R[e[2]]=t
W.sort(); n=len(W); f=T/1e6*34
print('%d times a game thread became ready; waits: middle %.0f us, 90%% %.0f, 99%% %.0f, longest %.1f ms; together %.1f ms a frame over all threads; longer than 100 us: %d a frame, %.1f ms'%(n,W[n//2][0],W[int(.9*n)][0],W[int(.99*n)][0],W[-1][0]/1000,sum(w for w,_ in W)/1000/f,sum(w>100 for w,_ in W)/f,sum(w for w,_ in W if w>100)/1000/f))
by=C.Counter(); 
for w,x in W: by[names.get(x,x) if isinstance(names,dict) else x]+=w
print('who waits, ms a frame:',[(k,round(v/1000/f,2)) for k,v in by.most_common(10)])
