"""If frame N's lighting (from its list <from> on) ran beside frame N+1's first batch (lists 0..<to>): every surface and buffer both touch, N's side read or written.
usage: clash3.py <from> <to>"""
import re,sys,collections as C
import collide
def ran(f):
    raw=open(f,encoding='utf8',errors='replace').read(); order=[x.lstrip('c') for x in raw.split('\n',1)[0].split()[1:]]; ids=list(dict.fromkeys(re.findall(r'^(\d+)\.\d+ ',raw,re.M)))
    F=collide.load(f); at={i:F[k] for k,i in enumerate(ids)}; return [at.get(x,[]) for x in order]
a,b=int(sys.argv[1]),int(sys.argv[2]); A=ran('sheet1/f-1-list.txt'); B=ran('sheet1/f-2-list.txt'); print('N has',len(A),'lists')
G=12
def grains(s,most=0x400000):
    for x in s:
        if isinstance(x,str): yield x
        elif x[1]-x[0]<=most:
            for g in range(x[0]>>G,(x[1]+4095)>>G): yield g
def table(lists):
    r=C.defaultdict(set);w=C.defaultdict(set)
    for L in lists:
        for n,rd,wr in L:
            for g in grains(rd): r[g].add(n[:40])
            for g in grains(wr): w[g].add(n[:40])
    return r,w
nr,nw=table(A[a:]); mr,mw=table(B[:b+1])
for title,x,y in (('N+1 writes what N still reads',mw,nr),('N+1 writes what N still writes',mw,nw),('N+1 reads what N is still to write (it would see the frame before)',mr,nw)):
    both=[k for k in x if k in y]; T=[k for k in both if isinstance(k,str)]; U=sorted(k for k in both if not isinstance(k,str))
    runs=[]
    for g in U:
        if runs and g==runs[-1][1]+1: runs[-1][1]=g
        else: runs.append([g,g])
    print('==',title,': %d surfaces, %d stretches of buffers (%.1f MB)'%(len(T),len(runs),len(U)*4/1024))
    for k in T[:26]: print('   %-7s N+1: %-62s N: %s'%(k,'; '.join(sorted(x[k])[:2])[:62],'; '.join(sorted(y[k])[:3])[:90]))
    for s,e in sorted(runs,key=lambda r:r[0]-r[1])[:14]: print('   %x +%d KB  N+1: %-50s N: %s'%(s<<G,(e-s+1)*4,'; '.join(sorted(x[s])[:2])[:50],'; '.join(sorted(y[s])[:2])[:80]))
