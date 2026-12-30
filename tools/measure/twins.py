"""How long each group of threads runs with its core's other half busy, and with whom (12/26). usage: twins.py <pack> <fps>"""
import pickle,sys,re,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); cs,nm,F,st=D['cs'],D['names'],D['F'],D['st']
own=set(t for _,t in D['sm']); isjob=Co.Counter(); tot=Co.Counter()
pool=set()
jb=[bool(re.search('job_own|221c246|7fffa792c2',x)) for x in F]
for (t,tid),v in st.items():
    if any(jb[x] for x in v): isjob[tid]+=1
    tot[tid]+=1
def grp(t):
    if t==0: return 'idle'
    if t not in own: return 'other programs'
    n=nm.get(t,'?')
    if n=='main': return 'main thread'
    if isjob[t]>0.5*tot[t] and tot[t]>200: return 'game workers'
    n=re.sub(r'[\d#:. -]+$','',n)
    return n if n in('larp-list','dstorage','larp-apu') or n.startswith(('larp-list','dstorage','larp-dstorage')) else ('game, other' if n in('Unknown','?','') else 'ours, other')
G={}
g=lambda t: G.setdefault(t,grp(t))
now=[0]*36; last=cs[0][0]; T=Co.defaultdict(Co.Counter); busy=Co.Counter(); cores=Co.Counter(); span=0
for t,new,old,cpu,_ in cs:
    if not 0<=cpu<36: continue
    d=t-last
    if d>0:
        span+=d; k=0; b=0
        for c in range(0,36,2):
            a,z=now[c],now[c+1]
            b+=(a!=0)+(z!=0); k+=(a!=0)or(z!=0)
            if a: T[g(a)][g(z)]+=d
            if z: T[g(z)][g(a)]+=d
        cores[k]+=d; busy[b]+=d
    last=t; now[cpu]=new
ms=1000/fps; print('of a frame of %.1f ms; busy on average: %.1f of 36 halves, %.1f of 18 cores; all 18 cores busy %.0f%% of the time'%(ms,sum(k*v for k,v in busy.items())/span,sum(k*v for k,v in cores.items())/span,100*cores[18]/span))
print('%-16s %9s %8s   shared with'%('group','ms/frame','shared'))
for a,C in sorted(T.items(),key=lambda x:-sum(x[1].values())):
    s=sum(C.values()); 
    if s/span*ms<2: continue
    print('%-16s %9.1f %7.0f%%   %s'%(a,s/span*ms,100*(1-C['idle']/s),', '.join('%s %.0f%%'%(b,100*c/s) for b,c in C.most_common(8) if b!='idle')))
print('threads by group:',{k:sum(1 for x in G.values() if x==k) for k in set(G.values())})
