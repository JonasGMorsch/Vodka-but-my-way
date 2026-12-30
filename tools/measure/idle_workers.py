"""How long each group of workers is in no job while the main queue has a line (12/26): by queue-0 line length. usage: idle_workers.py <jobs.bin>"""
import sys,io,contextlib
src=open(__file__.replace('idle_workers.py','job_order.py'),encoding='utf-8').read(); sys.argv=['x',sys.argv[1]]; g={'__file__':__file__.replace('idle_workers.py','job_order.py')}
with contextlib.redirect_stdout(io.StringIO()): exec(src,g)
P,puts,hz,turns,bisect,Co,S=[g[k] for k in('P','puts','hz','turns','bisect','Co','S')]; us=hz/1e6; z=hz/1e3*turns
qs=Co.defaultdict(Co.Counter)
for r in S: qs[int(r[6])][int(r[5])>>8&255]+=1
A=[t for t,c in qs.items() if c[0]>.8*sum(c.values())]; B=[t for t,c in qs.items() if t not in A and c[1]>.4*sum(c.values())]
used=set(); ev=[]
for r in S:
    q=int(r[5])>>8&255; t=int(r[6]); k=0 if t in A else 1 if t in B else 2
    ev.append((int(r[0]),0,k)); ev.append((int(r[1]),1,k))
    if q in(0,1):
        p=puts.get(int(r[2]),[]); i=bisect.bisect_right(p,(int(r[0]),1<<60))-1; key=(int(r[2]),i); i=-1 if key in used else i; used.add(key)
        if i>=0 and int(r[0])-p[i][0]<20000*us: ev.append((p[i][0],2,q)); ev.append((int(r[0]),3,q))
ev.sort(); run=[0,0,0]; line=[0,0]; T=Co.Counter(); last=ev[0][0]; W=Co.Counter()
for t,e,k in ev:
    d=t-last; last=t
    T[min(run[0],len(A)),min(max(line[0],0),5),]+=d; 
    if line[0]>0: W[min(run[0],len(A)),min(run[1],len(B))]+=d
    if e==0: run[k]+=1
    elif e==1: run[k]-=1
    elif e==2: line[k]+=1
    else: line[k]-=1
tot=sum(T.values())
print('group A %d workers, group B %d'%(len(A),len(B)))
print('time with a line in queue 0: %.2f ms a turn; of it group A all busy: %.2f, and of that B with: '%(sum(W.values())/z,sum(v for (a,b),v in W.items() if a==len(A))/z)+'  '.join('%d busy %.2f'%(b,W[len(A),b]/z) for b in range(len(B)+1)))
lost=sum((len(B)-b)*v for (a,b),v in W.items() if a==len(A)); print('worker time of B not used while A is full and queue 0 has a line: %.2f ms a turn'%(lost/z))
