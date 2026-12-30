"""Frame 1's last lists against frame 2's first ones: every step of the tail, and what crosses."""
import sys
from collide import load,hits
A=load('sheet1/f-1-list.txt');B=load('sheet1/f-2-list.txt'); print(len(A),len(B),'lists; consecutive?')
f=lambda s:' '.join(x if isinstance(x,str) else '%x+%x'%(x[0],x[1]-x[0]) for x in sorted(s,key=str))
T=[(i,)+c for i in range(len(A)-5,len(A)) for c in A[i]]
for n,(i,name,r,w) in enumerate(T): print('%3d L%d %-48s R %s | W %s'%(n,i,name[:48],f({x for x in r if isinstance(x,str)})[:110],f(w)[:150]))
print('=== crossing')
for k in range(0,20):
    for n,(name,r,w) in enumerate(B[k]):
        for m,(i,tn,tr,tw) in enumerate(T):
            a=hits(tw,r); b=hits(w,tr); c=hits(w,tw)
            if a or b or c: print('N+1 list %d #%d %s <- tail %d %s: reads its result %s; writes what it reads %s; both write %s'%(k,n,name[:40],m,tn[:40],f(a)[:60],f(b)[:60],f(c)[:60]))
