"""12/27: the graphics queue's waits for an async queue: what the async side did in that time (ran, or had not begun), which list it was, and since when that one had been ready.
usage: async_waits.py <frames file> [first frame=0] [least ms=0.3]"""
import sys,collections as C,numpy as np,bisect
first=int(sys.argv[2]) if len(sys.argv)>2 else 0; least=float(sys.argv[3]) if len(sys.argv)>3 else .3
A=[];G=[];F={};W=[];N={}
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    c=l[0]
    if c=='L':
        p=l.split()
        if len(p)>=11 and int(p[1])>=first: (G if p[2]=='0' else A).append((float(p[6]),float(p[7]),float(p[4]),float(p[3]),int(p[1]),p[8],p[9]))
    elif c=='W':
        p=l.split()
        if len(p)>=10 and int(p[1])>=first and 'q' in p[8]: W.append((float(p[2]),float(p[9]),int(p[1]),float(p[5]),p[8],p[4]))
    elif c=='F': p=l.split(None,4); F[int(p[1])]=(float(p[2]),float(p[3]))
    elif c=='K': p=l.rstrip('\n').split(' ',2); N[p[1]]=p[2]
A.sort();G.sort(); ends=sorted((a[1],i) for i,a in enumerate(A)); E=[e for e,_ in ends]; gs=[g[0] for g in G]
NM={l.split()[0]:l.split(None,2)[2].strip() for l in open('@WORK@/victory-cache/shader-names.txt') if len(l.split())>2}
def nm(k):
    n=N.get(k,'?'); return (NM.get(n[3:19],n) if n.startswith('cs=') else n)[:38]
n=len([k for k in F if k>=first]); S=[]
# which end of the pause the time names: the one a graphics list begins at
hit=sum(1 for w in W for i in [bisect.bisect_left(gs,w[1]-2)] if i<len(gs) and abs(gs[i]-w[1])<=3); print(n,'frames,',len(W),'waits; their time is where a graphics list begins in',hit)
tot=C.Counter();by=C.defaultdict(list)
for ms,t,k,at,q,behind in W:
    if ms<least: continue
    e=t; b=t-ms*1e3; i=bisect.bisect_right(E,e+30)-1
    if i<0: continue
    a=A[ends[i][1]]; run=max(0,min(a[1],e)-max(a[0],b))/1e3; other=sum(max(0,min(x[1],e)-max(x[0],b)) for x in A[max(0,ends[i][1]-8):ends[i][1]+8] if x is not a)/1e3; idle=ms-min(ms,run+other)
    prev=[x for x in A[max(0,ends[i][1]-6):ends[i][1]] if x[1]<=a[0]+5]; since=(a[0]-max([x[1] for x in prev]))/1e3 if prev else 99
    tot['all']+=ms;tot['the list it waited for ran']+=run;tot['other async lists ran']+=min(other,ms-min(ms,run));tot['no async list ran']+=idle
    by[nm(a[5]),nm(a[6])].append((ms,run,idle,(a[0]-a[2])/1e3,since,(e-a[1])/1e3,at/F.get(k,(33,))[0]))
print('a frame: '+', '.join('%s %.2f ms'%(x,v/n) for x,v in tot.items()))
print('waited for the list (first, last kind) | times | ms a frame | median wait, p90 | of it running, not begun | ready before it began | behind the async list before | place in the frame')
for k,v in sorted(by.items(),key=lambda x:-sum(y[0] for y in x[1]))[:12]:
    v=np.array(v); print('  %-38s %-38s | %5d | %.3f | %.2f %.2f | %.2f %.2f | %.1f | %.2f | %.0f%%'%(*k,len(v),v[:,0].sum()/n,np.median(v[:,0]),np.percentile(v[:,0],90),v[:,1].mean(),v[:,2].mean(),np.median(v[:,3]),np.median(v[:,4]),100*np.median(v[:,6])))
