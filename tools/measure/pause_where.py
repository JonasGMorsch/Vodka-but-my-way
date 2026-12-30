"""12/27: the pauses of usual frames that nobody accounts for (handed over in time, no wait seen): between which work, how long, how often, where. usage: pause_where.py <file of single frames>"""
import sys,io,contextlib
A=sys.argv; sys.argv=[A[0],A[1],'.05']
src=open('pause_why.py',encoding='utf8').read().split("big=sorted(")[0]
import re
src=src.replace("W[int(p[1])].append((float(p[2]),p[4],float(p[5]),p[6],p[7],p[8]))","W[int(p[1])].append((float(p[2]),p[4],float(p[5]),p[6],p[7],p[8],p[3]))").replace("ms,_,_,b,h,waits=w","ms,_,_,b,h,waits=w[:6]")
with contextlib.redirect_stdout(io.StringIO()): exec(src)
G=C.defaultdict(list)
for k in U:
    for w in W[k]:
        if w[0]>=.05: G[cause(w),nm(w[6]),nm(w[1])].append((w[0],w[2]/F[k][0],k,f(w[4])))
print(len(U),'usual frames'); n=len(U)
for (c,a,b),v in sorted(G.items(),key=lambda x:-sum(q[0] for q in x[1]))[:22]:
    x=np.array([q[0] for q in v]); at=np.array([q[1] for q in v]); h=np.array([q[3] for q in v])
    print('%.3f ms a frame, in %4.1f%% of them, median %.2f p90 %.2f, at %2.0f%% of the frame, handed %.1f ms before | %s | %s  ->  %s'%(x.sum()/n,100*len({q[2] for q in v})/n,np.median(x),np.percentile(x,90),100*np.median(at),-np.nanmedian(h),c,a,b))
