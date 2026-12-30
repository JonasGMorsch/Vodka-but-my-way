"""Where the named threads of ours sleep, by our function under the wait (12/25). usage: blocked_by.py <rows> <thread substring,...> <pack> [<pack> ...]
ms per second of trace, summed over the threads of the name."""
import sys,pickle,collections,re
rows=int(sys.argv[1]); want=sys.argv[2].split(','); A=[]; names=[]
for p in sys.argv[3:]:
    D=pickle.load(open(p,'rb')); F,N,st=D['F'],D['names'],D['st']; C=collections.Counter(); off={}
    T=[c[0] for c in D['cs']]; sec=(T[-1]-T[0])/1e6
    for t,new,old,cpu,why in D['cs']:
        n=N.get(old)
        if n and any(w in n for w in want): off[old]=t
        if new in off:
            v=st.get((t,new)); g=next(w for w in want if w in N[new])
            fs=[re.sub(r'<[^<>]*>','',re.sub(r'<[^<>]*>','',F[i])).replace('larp-134-v6.exe!','') for i in v if F[i].startswith(('larp-134','amdxc','D3D12Core','mimalloc'))][:2] if v else []
            C[g,' < '.join(f[-60:] for f in fs) or 'no frame of ours']+=(t-off.pop(new))/1e3/sec
    A.append(C)
K=sorted({k for c in A for k in c},key=lambda k:-max(c[k] for c in A))[:rows]
print(' '.join('%14s'%p.split('/')[-1][:14] for p in sys.argv[3:]))
for k in K: print(' '.join('%14.1f'%c[k] for c in A),k[0],'|',k[1])
