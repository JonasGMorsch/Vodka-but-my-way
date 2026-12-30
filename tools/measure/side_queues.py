"""12/27: what each queue of the card's does a real frame, when in the frame, and how the main queue fares under it. usage: side_queues.py <dxg.gz>"""
import sys,numpy as np,collections as C,bisect
exec(open('spike_trace.py',encoding='utf8').read().split("U={c:union")[0])
def solid(v):
    return union(v)
Q=C.defaultdict(list); sb=C.defaultdict(C.Counter)
for (c,ty),v in iv.items():
    if ty=='0': Q[c]=solid(v)
P=sorted(pres); best=min((0,1),key=lambda o:np.var(np.diff(P[o::2])[:300])); P=np.array(P[best::2]); n=len(P)-1; print(n,'real frames of %.1f ms'%(np.mean(np.diff(P))/1e3))
for c,v in sorted(Q.items(),key=lambda x:-sum(b-a for a,b in x[1]))[:9]:
    tot=sum(b-a for a,b in v)/1e3/n; h=np.zeros(30)
    for a,b in v:
        i=bisect.bisect_right(P,a)-1
        if 0<=i<n:
            for q in range(30):
                lo=P[i]+(P[i+1]-P[i])*q/30; hi=P[i]+(P[i+1]-P[i])*(q+1)/30; h[q]+=max(0,min(b,hi)-max(a,lo))/(hi-lo)
    print('%s %5.2f ms a frame, %.1f pieces, %s | %s'%(c[-8:],tot,len(v)/n,who[c].most_common(1)[0][0][:22] if who[c] else '?',''.join(' .:-=+*#%@'[min(9,int(10*x/n))] for x in h)))
