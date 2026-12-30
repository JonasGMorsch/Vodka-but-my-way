import re,sys
from collide import load,hits
A=load('sheet1/f-1-list.txt');B=load('sheet1/f-2-list.txt')
L=[c for l in A[-5:] for c in l]; i=next(k for k,c in enumerate(L) if 'tex863:Target' in c[0]); T=L[i:]
rd=set().union(*(r for _,r,_ in T));wr=set().union(*(w for _,_,w in T))
f=lambda s:' '.join(x if isinstance(x,str) else '%x+%x'%(x[0],x[1]-x[0]) for x in sorted(s,key=str))
print('tail',len(T),'commands; reads from before it:',f({x for x in rd if isinstance(x,str)}-{x for x in wr if isinstance(x,str)}))
for k in range(0,10):
    rays=[n for n,(name,_,_) in enumerate(B[k]) if 'Raytrace' in name]
    a={};b={}
    for name,r,w in B[k]:
        for x in hits(w,rd|wr): a.setdefault(f({x}),set()).add(name[:40])
        for x in hits(wr,r): b.setdefault(f({x}),set()).add(name[:40])
    print(k,len(B[k]),'rays',rays[:2],'| writes over:',{x:list(v)[:2] for x,v in a.items()},'| reads results:',{x:list(v)[:2] for x,v in b.items()})
print('rays in list 10 at',[n for n,(name,_,_) in enumerate(B[10]) if 'Raytrace' in name][:2])
for t in ['tex32','tex120','tex244','tex42','tex56','tex320','tex7','tex8','tex375','tex99','tex608','tex251','tex407','tex358']:
    print(t,'read by',sorted({n[:44] for n,r,_ in T if t in r}),'| written in N+1 lists',sorted({k for k in range(len(B)) if any(t in w for _,_,w in B[k])})[:8])
