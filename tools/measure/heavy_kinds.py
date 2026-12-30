"""12/27: what the card does more of in frames with much WORK (not long because of pauses), against all steady frames; and what a usual frame is made of. usage: heavy_kinds.py <file of single frames>[,more] [least share=2 %]"""
import sys,collections as C,numpy as np,re
NM={l.split()[0]:l.split(None,2)[2].strip() for l in open('@WORK@/victory-cache/shader-names.txt') if len(l.split())>2}
R=[]
for path in sys.argv[1].split(','):
    N={};rows=[]
    for l in open(path,errors='replace'):
        p=l.split()
        if l[0]=='K': N[p[1]]=l.rstrip('\n').split(' ',2)[2]
        elif l[0]=='F' and len(p)>8:
            k=C.Counter()
            for x in p[5:]:
                if x.startswith('made='): continue
                a,b=x.split('='); n=N.get(a[1:],'?'); n=('Q%s '%a[0])+(n[3:19]+' '+NM.get(n[3:19],'')[:42] if n.startswith('cs=') else 'draws %d targets%s'%(n.count(':Target'),' depth' if ':Depth' in n else '') if n.startswith('draws') else n[:44]); k[n]+=float(b)
            rows.append((int(p[1]),float(p[2]),float(p[3]),float(p[4]),k))
    n=max(r[0] for r in rows); R+=[r for r in rows if r[0]>n//3 and 22<r[1]<60 and r[2]>18]
w=np.array([r[2] for r in R]); lim=np.percentile(w,98); H=[r for r in R if r[2]>=lim]; print('%d frames; graphics work: middle %.1f, 90%% %.1f, 98%% %.1f, most %.1f ms'%(len(R),*np.percentile(w,[50,90,98,100])))
T=C.Counter();S=C.Counter()
for r in R:
    for k,v in r[4].items(): T[k]+=v/len(R)
for r in H:
    for k,v in r[4].items(): S[k]+=v/len(H)
print('heaviest 2%%: %.1f ms of graphics, %.1f of compute (usual %.1f, %.1f). What there is more of:'%(np.mean([r[2] for r in H]),np.mean([r[3] for r in H]),w.mean(),np.mean([r[3] for r in R])))
for k in sorted(set(T)|set(S),key=lambda k:-(S[k]-T[k]))[:22]: print('  %+.2f  (%.2f -> %.2f)  %s'%(S[k]-T[k],T[k],S[k],k))
print('a usual frame:'); [print('  %.2f  %s'%(v,k)) for k,v in T.most_common(36)]
