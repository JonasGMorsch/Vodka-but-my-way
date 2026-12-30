"""12/27: every kind of job that runs long in ONE piece, by what the main thread would win if it were cut into as many as there are free workers. usage: big_jobs.py <jobs.bin> [least us=200]"""
import sys,io,contextlib
src=open('chain_total.py',encoding='utf-8').read(); least=float(sys.argv[2]) if len(sys.argv)>2 else 200
b=io.StringIO(); sys.argv=['chain_total.py',sys.argv[1],'100000']; g={'__file__':'chain_total.py'}
with contextlib.redirect_stdout(b): exec(src,g)
R=[]
for l in b.getvalue().splitlines()[2:]:
    a=l.split('|'); 
    if len(a)<3 or not a[0].split()[0][0].isdigit(): continue
    c,q=map(float,a[0].split()); n,m,p,t=map(float,a[1].split()); R.append((c,q,n,m,p,t,a[2].strip()))
W=[r for r in R if r[3]>=least or r[4]>=2*least]
print('%d kinds of jobs on the chains; long in one piece: %d, together %.2f ms of the chain, %.2f ms of work a turn'%(len(R),len(W),sum(r[0] for r in W),sum(r[5] for r in W)))
for r in sorted(W,key=lambda r:-r[0])[:45]: print('chain %.3f line %.3f | %6.1f runs, middle %6.0f us, p95 %6.0f, all %6.2f ms | %s'%r)
