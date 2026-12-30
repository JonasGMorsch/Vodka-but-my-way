"""12/27: with the title's own async compute: each list of its compute queue, when it runs against the graphics queue's frames (is the frame before still running?), and what it is. usage: async_places.py <frames file>"""
import sys,collections as C,numpy as np
N={};G=C.defaultdict(list);Q=C.defaultdict(list)
for l in open(sys.argv[1],errors='replace'):
    p=l.split()
    if l[0]=='K': N[p[1]]=l.rstrip('\n').split(' ',2)[2]
    elif l[0]=='L' and len(p)==11: (G if p[2]=='0' else Q)[int(p[1])].append((*[float(x)/1e3 for x in p[3:8]],p[8],p[9],p[10]))
NM={l.split()[0]:l.split(None,2)[2].strip() for l in open('@WORK@/victory-cache/shader-names.txt') if len(l.split())>2}
nm=lambda k:(lambda n:NM.get(n[3:19],n)[:38] if n.startswith('cs=') else n[:38])(N.get(k,'?'))
n=max(G); ks=[k for k in sorted(G) if k>n//3 and k-1 in G]; T=C.defaultdict(list); cnt=[]
for k in ks:
    g=sorted(G[k],key=lambda x:x[3]); pg=max(x[4] for x in G[k-1]); st=g[0][3]; end=max(x[4] for x in g); q=sorted(Q.get(k,[]),key=lambda x:x[3]); cnt.append(len(q))
    seen=C.Counter()
    for x in q:
        if x[3]<x[2]-1: continue
        key=nm(x[5]); seen[key]+=1; T[key,seen[key]].append((x[3]-st,x[4]-st,x[4]-x[3],x[3]-pg,x[2]-st,st-pg))
print(len(ks),'frames,',np.median(cnt),'compute lists a frame')
R=sorted(((np.median([v[0] for v in V]),k,V) for k,V in T.items() if len(V)>len(ks)*.4),key=lambda x:x[0])
print('begins | ends | takes | handed over (ms from the first graphics list of its frame) | begins while the frame before still runs')
for m,k,V in R[:70]: a=np.array(V); print('  %6.1f %6.1f %5.2f %6.1f   %3.0f%%  %s #%d'%(m,np.median(a[:,1]),np.median(a[:,2]),np.median(a[:,4]),100*(a[:,3]<-.05).mean(),*k))
