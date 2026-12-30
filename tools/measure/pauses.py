"""12/27: where the graphics queue does nothing between its lists, in usual frames and in single long ones. usage: pauses.py <file of single frames> [more ms=4]"""
import sys,collections as C,numpy as np
need=float(sys.argv[2]) if len(sys.argv)>2 else 4.; N={};F={};W=C.defaultdict(list)
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    p=l.split()
    if l[0]=='K': N[p[1]]=l.rstrip('\n').split(' ',2)[2]
    elif l[0]=='W' and len(p)==6: W[int(p[1])].append((float(p[2]),p[3],p[4],float(p[5])))
    elif l[0]=='F': F[int(p[1])]=(float(p[2]),float(p[3]),[int(x) for x in p[-1][5:].split(',')] if p[-1].startswith('made=') else [0]*7)
NM={l.split()[0]:l.split(None,2)[2].strip() for l in open('@WORK@/victory-cache/shader-names.txt') if len(l.split())>2}
def nm(k):
    n=N.get(k,'?'); return (NM.get(n[3:19],n)[:40]) if n.startswith('cs=') else ('draws %d%s'%(n.count(':Target'),'+depth' if ':Depth' in n else '') if n.startswith('draws') else n)
K=[k for k in sorted(F) if 22<F[k][0]<60 and F[k][1]>18]; ok=set(K); t={k:F[k][0] for k in K}; L=[];U=[]
for i,k in enumerate(K):
    w=[t[j] for j in range(k-12,k+13) if j in ok]
    if len(w)<18: continue
    m=np.median(w); (L if t[k]-m>need else U if abs(t[k]-m)<1.5 else []).append(k)
print('%d usual frames of %.1f ms (card works %.1f), %d long ones of %.1f (works %.1f)'%(len(U),np.mean([t[k] for k in U]),np.mean([F[k][1] for k in U]),len(L),np.mean([t[k] for k in L]),np.mean([F[k][1] for k in L])))
def table(S):
    c=C.Counter();n=C.Counter()
    for k in S:
        for ms,a,b,at in W[k]: c[nm(a),nm(b)]+=ms/len(S); n[nm(a),nm(b)]+=1/len(S)
    return c,n
a,na=table(U); b,nb=table(L); print('pauses of 0.1 ms and more: usual %.2f ms, long %.2f ms'%(sum(a.values()),sum(b.values())))
for k in sorted(set(a)|set(b),key=lambda k:-(b[k]-a[k]))[:9]: print('  %+.2f ms (%.2f -> %.2f; %.2fx -> %.2fx) between [%s] and [%s]'%(b[k]-a[k],a[k],b[k],na[k],nb[k],*k))
print('longest:',[('%.1f'%w[0],nm(w[1])[:22],nm(w[2])[:22],'at %.0f'%w[3],'new triangles %dk'%(F[k][2][1]/1e3)) for k in sorted(L,key=lambda k:-max([w[0] for w in W[k]]+[0]))[:6] for w in [max(W[k])] if W[k]])
