"""12/27: the runs of one job of the title's (samples of 1 ms with its name in the stack, one behind the other on a thread): how long, how many side by side, and what the long ones do.
usage: long_task.py <pack.pkl> [name=lpt_exec_task] [long ms=12]"""
import sys,pickle,re,collections as C,numpy as np
D=pickle.load(open(sys.argv[1],'rb')); name=sys.argv[2] if len(sys.argv)>2 else 'lpt_exec_task'; big=float(sys.argv[3]) if len(sys.argv)>3 else 12
F,st=D['F'],D['st']; has=np.array([name in f for f in F]); by=C.defaultdict(list)
for t,x in D['sm']: by[x].append(t)
off=C.defaultdict(list)
for c in D['cs']: off[c[2]].append((c[0],c[4]))
J=[]
for x,T in by.items():
    T.sort(); cur=None; O=[t for t,w in off[x] if w=='Waiting']; import bisect
    for t in T:
        s=st.get((t,x)); y=bool(s) and any(has[i] for i in s)
        if y and cur and t-cur[1]<2600 and bisect.bisect(O,t)==bisect.bisect(O,cur[1]): cur[1]=t; cur[2].append(t)
        elif y:
            if cur: J.append((*cur,x))
            cur=[t,t,[t]]
        elif cur and t-cur[1]<2600 and s: pass
    if cur: J.append((*cur,x))
L=np.array([(b-a)/1e3+1 for a,b,_,_ in J]); sec=(D['cs'][-1][0]-D['cs'][0][0])/1e6
print('%d runs in %.1f s, %.0f ms of CPU a second; longer than 4/8/12/16/20 ms: %s'%(len(J),sec,sum(len(j[2]) for j in J)/sec,[int((L>k).sum()) for k in(4,8,12,16,20)]))
def short(f):
    f=f.split('!')[-1]; q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return re.sub(r'^(hustler_pc|vodka|larp_\w+)::(render::)?','',f)[-60:]
def prof(S,k):
    c=C.Counter(); n=0
    for a,b,T,x in S:
        for t in T: s=st[(t,x)]; n+=1; c[short(F[s[k]]) if len(s)>k else '']+=1
    return c,n
A=[j for j,l in zip(J,L) if l>big]; B=[j for j,l in zip(J,L) if l<=big]
print(len(A),'long ones, middle %.1f ms'%(np.median(L[L>big]) if A else 0)); a,n=prof(A,0); b,m=prof(B,0)
for f,v in a.most_common(28): print('  %5.1f%% (others %5.1f%%) %s'%(100*v/n,100*b[f]/max(m,1),f))
mods=C.Counter()
for a_,b_,T,x in A:
    for t in T: mods[F[st[(t,x)][0]].split('!')[0]]+=1
print('modules:',[(k,'%.0f%%'%(100*v/n)) for k,v in mods.most_common(6)])
