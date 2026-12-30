"""12/27: slow stretches (three frames each, for a line may hold two frames' work) and the price of structures by what they were made of. usage: slow_fit.py <file>"""
import sys; sys.argv=[sys.argv[0],sys.argv[1]]
import io,contextlib
with contextlib.redirect_stdout(io.StringIO()): exec(open('slow_kinds.py',encoding='utf8').read())
import numpy as np
w=3; W3=[]
for i in range(0,len(G)-w):
    g=G[i:i+w]; W3.append((sum(f[0] for f in g)/w,g,i))
W3.sort(key=lambda x:x[0]); n=len(W3); us=[f for x in W3[n//4:3*n//4] for f in x[1]]; sl=[f for x in W3[int(n*.97):] for f in x[1]]; A,B=mean(us),mean(sl)
print('three frames each: usual %.1f ms, slowest 3%% %.1f ms; graphics work %.2f -> %.2f, compute %.2f -> %.2f'%(S.mean(f[0] for f in us),S.mean(f[0] for f in sl),S.mean(f[1] for f in us),S.mean(f[1] for f in sl),S.mean(f[2] for f in us),S.mean(f[2] for f in sl)))
for k in sorted(set(A)|set(B),key=lambda k:A.get(k,0)-B.get(k,0))[:16]: print('  %+.2f ms (%.2f -> %.2f) q%s %s'%(B.get(k,0)-A.get(k,0),A.get(k,0),B.get(k,0),k[0],N.get(k[1:],'?')[:110]))
for k in sorted(set(A)|set(B),key=lambda k:B.get(k,0)-A.get(k,0))[:3]: print('  %+.2f ms (%.2f -> %.2f) q%s %s'%(B.get(k,0)-A.get(k,0),A.get(k,0),B.get(k,0),k[0],N.get(k[1:],'?')[:110]))
T=next(k for k in R if N[k[1:]]=='structures for rays'); X=np.array([[1]+G[i-1][4][:4] for i in range(1,len(G))],float); y=np.array([G[i][3].get(T,0) for i in range(1,len(G))]); c,*_=np.linalg.lstsq(X,y,rcond=None); r=y-X@c
print('triangle builds = %.2f ms + %.1f us a new one + %.2f us a thousand triangles + %.1f us an update + %.2f us a thousand triangles of those; explains %.0f%%'%(c[0],c[1]*1e3,c[2]*1e6,c[3]*1e3,c[4]*1e6,100*(1-r.var()/y.var())))
Q=np.array([f[4] for f in G],float); print('a frame: median / 95%% / most: '+'; '.join('%s %d / %d / %d'%(nm,*np.percentile(Q[:,j],[50,95]),Q[:,j].max()) for j,nm in enumerate(('new','their triangles','updated','their triangles','instances','made smaller'))))
