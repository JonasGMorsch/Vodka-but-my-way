"""The end of one frame against the next frame's first lists, in the order they RAN (first line of the file)."""
import re,sys,collections as C
import collide
from collide import hits
def ran(f):
    F=collide.load(f); raw=open(f,encoding='utf8',errors='replace').read(); head=raw.split('\n',1)[0].split()[1:]; ids=[]
    for m in re.finditer(r'^(\d+)\.\d+ ',raw,re.M):
        if (i:=m[1]) not in ids[-1:] and i not in ids: ids.append(i)
    at={i:F[k] for k,i in enumerate(ids)}
    return [(x,at.get(x.lstrip('c'),[])) for x in head]
A=ran('sheet1/f-1-list.txt');B=ran('sheet1/f-2-list.txt')
k=next(i for i,(n,L) in enumerate(A) if any('tex863:Target' in c[0] for c in L)); L=[c for n,l in A[k:] for c in l]
i=next(j for j,c in enumerate(L) if 'tex863:Target' in c[0]); T=L[i:]; before=[c for n,l in A[:k] for c in l]+L[:i]
rd=set().union(*(r for _,r,_ in T));wr=set().union(*(w for _,_,w in T))
rd|={'tex42'}   # (the upscaling itself reads the colour)
f=lambda s:' '.join(x if isinstance(x,str) else '%x+%x'%(x[0],x[1]-x[0]) for x in sorted(s,key=str))
print('A ends with',[n for n,_ in A[k-2:]],'tail',len(T))
who=lambda x,side:sorted({n[:34] for n,r,w in T if x in (r if side else w)})[:3]
for p,(n,l) in enumerate(B[:26]):
    a={};b={}
    for name,r,w in l:
        for x in hits(w,rd|wr):
            if isinstance(x,str): a.setdefault(x,name[:44])
            else: a.setdefault('buffers',set()).add(name[:26])
        for x in hits(wr,r): b.setdefault(f({x}),name[:44])
    d=sum(c[0].startswith('draw') for c in l)
    print('%2d %s %4d (%d draws) %s ... %s\n      over: %s\n      reads results: %s'%(p,n,len(l),d,l[0][0][:36] if l else '',l[-1][0][:36] if l else '',{x:(v if isinstance(v,str) else sorted(v)[:3]) for x,v in a.items()} or '-',b or '-'))
