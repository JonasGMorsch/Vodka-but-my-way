"""12/27: what the card does more of in single long frames than in the frames around them (file of single frames as of 12/27 08:40: each line has one frame's own work). usage: spike_kinds.py <file> [more ms than around=4]"""
import sys; need=float(sys.argv[2]) if len(sys.argv)>2 else 4.; sys.argv=[sys.argv[0],sys.argv[1]]
import io,contextlib
with contextlib.redirect_stdout(io.StringIO()): exec(open('slow_kinds.py',encoding='utf8').read())
import numpy as np
NM={l.split()[0]:l.split(None,2)[2].strip() for l in open('../shader-names.txt') if len(l.split())>2}
def nm(k):
    n=N.get(k[1:],'?'); return n+' '+NM.get(n[3:19],'')[:44] if n.startswith('cs=') else ('draws, %d targets%s'%(n.count(':Target'),' and depth' if ':Depth' in n else '') if n.startswith('draws') else n)
took=np.array([f[0] for f in G]); n=len(G); loc=np.array([np.median(took[max(0,i-12):i+13]) for i in range(n)]); S0=[i for i in range(20,n-20) if took[i]-loc[i]>need and took[i]==took[i-3:i+4].max()]
print(n,'frames,',len(S0),'single long ones, on average %.1f ms against %.1f around'%(took[S0].mean(),loc[S0].mean()))
names=sorted({nm(k) for f in G for k in f[3]}); ix={x:i for i,x in enumerate(names)}; X=np.zeros((n,len(names)+2+7))
for i,f in enumerate(G):
    for k,v in f[3].items(): X[i,ix[nm(k)]]+=v
    X[i,-9]=f[1]; X[i,-8]=f[2]; X[i,len(names)+2:len(names)+2+min(7,len(f[4]))]=f[4][:7]
out=np.zeros(X.shape[1])
for i in S0:
    w=np.r_[i-12:i-3,i+6:i+15]; w=w[(w>=0)&(w<n)]; out+=X[i]-X[w].mean(0)
out/=max(len(S0),1); base=np.median(X,0)
print('more than around: graphics work %+.2f ms, compute %+.2f ms; new structures %+.0f (usual %.0f), their triangles %+.0f (usual %.0f), updated %+.0f, instances %+.0f'%(out[-9],out[-8],out[-7],base[-7],out[-6],base[-6],out[-5],out[-3]))
for j in np.argsort(-np.abs(out[:len(names)]))[:14]: print('  %+.2f ms (usual %.2f) %s'%(out[j],base[j],names[j][:90]))
big=sum(1 for i in S0 if max(G[k][4][1] for k in range(i,i+1))>60000); print('of the long frames %d of %d have more than 60,000 new triangles recorded just before; of all frames %.0f%%'%(big,len(S0),100*np.mean([max(G[k][4][1] for k in range(i,i+1))>60000 for i in range(5,n-5)])))
