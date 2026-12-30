"""Did the jobs put up (LARP_JOB_ORDER) stand in line shorter (12/26)? The chain's jobs, moved or not: how many, time in line from put to begin, and how that time
is spread. usage: job_moved.py <jobs.bin>"""
import sys,io,contextlib
src=open(__file__.replace('job_moved.py','job_order.py'),encoding='utf-8').read(); sys.argv=['x',sys.argv[1]]; g={'__file__':__file__.replace('job_moved.py','job_order.py')}
with contextlib.redirect_stdout(io.StringIO()): exec(src,g)
P,puts,CH,hz,turns,nm,bisect,Co,S,sf,q=[g[k] for k in('P','puts','CH','hz','turns','nm','bisect','Co','S','sf','q')]; us=hz/1e6; z=hz/1e3*turns
base={}
for r in P:
    k=(int(r[5])>>8)&255; v=int(r[1]); base[k]=min(base.get(k,1<<63),v)
G=Co.defaultdict(list); un=Co.Counter()
for a,b,cur,k in CH:
    p=puts.get(int(cur[2]),[]); i=bisect.bisect_right(p,(int(cur[0]),1<<60))-1
    if i<0: continue
    r=P[p[i][1]]; m=int(r[1])!=base[(int(r[5])>>8)&255]; d=b-a; G[m].append(d)
    if not m: un[nm(cur)]+=d
for m,L in sorted(G.items()):
    L.sort(); n=len(L); t=sum(L)
    print('%s: %.1f a turn on the chain, in line %.2f ms a turn; each: median %.1f us, p90 %.0f, p99 %.0f; of the time: under 20 us %.0f%%, 20-100 %.0f%%, 100-500 %.0f%%, over %.0f%%'%(('put up' if m else 'as the title'),n/turns,t/z,L[n//2]/us,L[int(n*.9)]/us,L[int(n*.99)]/us,*[100*sum(x for x in L if lo*us<=x<hi*us)/max(1,t) for lo,hi in((0,20),(20,100),(100,500),(500,1e9))]))
print('not put up, most time in line: '+', '.join('%s %.2f'%(a,c/z) for a,c in un.most_common(14)))
# how long is the line when a chain job is put: jobs put before it and not begun, by queue
import numpy as np
pt=np.sort(P[:,0].astype(np.int64)); 
nb=Co.Counter(); n=0
wk=Co.defaultdict(list)
for r in S: wk[int(r[6])].append((int(r[0]),int(r[1])))
W=[([x[0] for x in v],[x[1] for x in v]) for v in wk.values()]
for a,b,cur,k in CH[::3]:
    if b-a<20*us: continue
    n+=1; busy=0
    for s,e in W:
        i=bisect.bisect_right(s,a+10*us)-1
        if i>=0 and e[i]>a+10*us: busy+=1
    nb[busy]+=1
print('workers in a job 10 us after such a put (those in line 20 us and more): '+'  '.join('%d: %.0f%%'%(k,100*v/n) for k,v in sorted(nb.items())))
