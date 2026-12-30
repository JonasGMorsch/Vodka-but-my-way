# 12/27: what a hand-over from job to job costs along the main thread's waits: jobs by length, gaps from put to start with a free worker, and who puts. usage: hops.py <jobs.bin>
import sys,io,contextlib,collections as C,numpy as np
f=sys.argv[1]; src=open('job_path.py',encoding='utf-8').read(); src=src[:src.index("tot=Co.defaultdict")]; g={'__file__':'x'}; sys.argv=['x',f]
with contextlib.redirect_stdout(io.StringIO()): exec(src,g)
R,P,W,hz,nm,rva,main,puts=[g[k] for k in('R','P','W','hz','nm','rva','main','puts')]; us=hz/1e6
T=len([1 for r in W if int(r[6])==main and rva(int(r[3]))=='67b779']) or 1
d=(R[:,1].astype('i8')-R[:,0].astype('i8'))/us
print('jobs a turn %.0f'%(len(R)/T))
for lo,hi in((0,.5),(.5,1),(1,2),(2,5),(5,20),(20,100),(100,1e9)):
    m=(d>=lo)&(d<hi); print('  %6.1f-%-6.0f us: %6.0f a turn, %.2f ms a turn'%(lo,min(hi,99999),m.sum()/T,d[m].sum()/1e3/T))
c=C.defaultdict(lambda:[0,0.])
for r,x in zip(R,d):
    if x<2: k=c[nm(r)]; k[0]+=1; k[1]+=x
print('shortest jobs (<2 us): a turn, mean us'); [print('  %7.1f %.2f  %s'%(v[0]/T,v[1]/v[0],k)) for k,v in sorted(c.items(),key=lambda q:-q[1][0])[:22]]
# same thread, one after another: how long between two jobs when the second had been put before the first ended
gap=[]
for t in set(R[:,6]):
    x=R[R[:,6]==t]; x=x[np.argsort(x[:,0],kind='stable')]; a=(x[1:,0].astype('i8')-x[:-1,1].astype('i8'))/us; gap.append(a[(a>=0)&(a<5)])
gap=np.concatenate(gap); print('between two jobs on a worker, those under 5 us: %.0f a turn, median %.2f us, sum %.2f ms a turn'%(len(gap)/T,np.median(gap),gap.sum()/1e3/T))
