"""Chain jobs that stand in line while a worker that could take them is free (12/26). Workers by pool (the queue they take most from first). For each chain job in
line: how long at least one worker of its own pool, or of any pool that may take it, was in no job. usage: job_free.py <jobs.bin>"""
import sys,io,contextlib
src=open(__file__.replace('job_free.py','job_order.py'),encoding='utf-8').read(); sys.argv=['x',sys.argv[1]]; g={'__file__':__file__.replace('job_free.py','job_order.py')}
with contextlib.redirect_stdout(io.StringIO()): exec(src,g)
CH,hz,turns,nm,bisect,Co,S=[g[k] for k in('CH','hz','turns','nm','bisect','Co','S')]; us=hz/1e6; z=hz/1e3*turns
wk=Co.defaultdict(list); qs=Co.defaultdict(Co.Counter)
for r in S: wk[int(r[6])].append((int(r[0]),int(r[1]))); qs[int(r[6])][int(r[5])>>8&255]+=1
own={}
for t,c in qs.items():
    own[t]=min(q for q,n in c.items() if n>.02*sum(c.values()))
print('workers: '+'  '.join('%d: %s'%(t,'/'.join('q%d %.0f%%'%(q,100*n/sum(c.values())) for q,n in sorted(c.items()))) for t,c in qs.items()))
IV={t:([x[0] for x in v],[x[1] for x in v]) for t,v in wk.items()}
def free(t,a,b):
    "ticks of [a,b) worker t is in no job"
    s,e=IV[t]; i=max(0,bisect.bisect_right(s,a)-1); u=0
    while i<len(s) and s[i]<b: u+=max(0,min(b,e[i])-max(a,s[i])); i+=1
    return b-a-u
def anyfree(ts,a,b):
    # merge the free gaps
    cuts=[]
    for t in ts:
        s,e=IV[t]; i=max(0,bisect.bisect_right(s,a)-1); p=a
        while i<len(s) and s[i]<b:
            if s[i]>p: cuts.append((p,s[i]))
            p=max(p,e[i]); i+=1
        if p<b: cuts.append((p,b))
    cuts.sort(); T=0; m=a
    for x,y in cuts:
        x=max(x,m)
        if y>x: T+=y-x; m=y
    return T
A=Co.Counter(); E=Co.Counter(); N=Co.Counter(); who=Co.Counter()
for a,b,cur,k in CH:
    q=int(cur[5])>>8&255; ts=[t for t in qs if qs[t][q]>0.002*sum(qs[t].values())]
    f=anyfree(ts,a,b); A[q]+=b-a; E[q]+=f; N[q]+=1; who[nm(cur)]+=f
for q in sorted(A): print('queue %d: chain jobs %.1f a turn, in line %.2f ms a turn, of it with a free worker that takes from it %.2f'%(q,N[q]/turns,A[q]/z,E[q]/z))
print('most: '+', '.join('%s %.2f'%(n,c/z) for n,c in who.most_common(12)))
# how full the workers are while the main thread waits
