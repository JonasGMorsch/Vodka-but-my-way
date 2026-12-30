# Per-queue GPU busy, idle gaps between submissions, submit->start wait from a PIX timing capture (.wpix = SQLite). usage: py -I pix_queues.py <capture.wpix>  (main queue = the one with most submissions)
import sqlite3,sys,collections
c=sqlite3.connect('file:%s?mode=ro'%sys.argv[1],uri=True)
q=lambda s,*a:c.execute(s,a).fetchall()
S=dict(q("select Id,Value from Strings"))
qs=q("select Id,TypeId,NameId from ApiCommandQueue")
ex=collections.defaultdict(list)
for qid,sub,b,e in q("select ApiCommandQueueId,SubmitTimestamp,BeginTimestamp,EndTimestamp from ApiQueueExecution where BeginTimestamp>0"):
    ex[qid].append((sub,b,e))
allb=[x for v in ex.values() for x in v]; t0=min(b for _,b,_ in allb); t1=max(e for *_,e in allb); span=t1-t0
def union(iv):
    iv=sorted(iv); out=[]
    for s,e in iv:
        if out and s<=out[-1][1]: out[-1][1]=max(out[-1][1],e)
        else: out.append([s,e])
    return out
print('span %.2f s'%(span/1e9))
for qid,ty,nm in qs:
    v=ex.get(qid)
    if not v: continue
    u=union([(b,e) for _,b,e in v]); busy=sum(e-s for s,e in u)
    gaps=sorted((u[i+1][0]-u[i][1] for i in range(len(u)-1)),reverse=True)
    lat=sorted(b-s for s,b,_ in v)
    print('queue %d %-12s %-26s execs %5d busy %5.1f%% | gaps: n=%d total %.1f ms, >1ms %d, >5ms %d, top %s | submit->start median %.2f ms p95 %.2f ms'%(
        qid,S.get(ty,ty),S.get(nm,'') if nm else '',len(v),100*busy/span,len(gaps),sum(gaps)/1e6,sum(g>1e6 for g in gaps),sum(g>5e6 for g in gaps),
        [round(g/1e6,1) for g in gaps[:5]],lat[len(lat)//2]/1e6,lat[int(len(lat)*.95)]/1e6))
u=union([(b,e) for _,b,e in allb]); busy=sum(e-s for s,e in u)
gaps=sorted((u[i+1][0]-u[i][1] for i in range(len(u)-1)),reverse=True)
print('ALL queues busy %.1f%%, idle %.1f ms over span, gaps>1ms %d top %s'%(100*busy/span,(span-busy)/1e6,sum(g>1e6 for g in gaps),[round(g/1e6,1) for g in gaps[:8]]))
print('frames', q("select * from GpuFrame"), [r[1] for r in c.execute('pragma table_info(GpuFrame)')])
main=max(ex,key=lambda k:len(ex[k])); print("main queue", main)
v=sorted(ex[main],key=lambda x:x[1]); w0=v[0][1]; w1=max(e for *_,e in v)
u=union([(b,e) for _,b,e in v]); busy=sum(e-s for s,e in u)
gaps=[u[i+1][0]-u[i][1] for i in range(len(u)-1)]
print('main queue own window %.2f s, busy %.1f%%, execs/s %.0f'%((w1-w0)/1e9,100*busy/(w1-w0),len(v)/((w1-w0)/1e9)))
b=collections.Counter(); t=collections.Counter()
for g in gaps:
    k='<10us' if g<1e4 else '10-50us' if g<5e4 else '50-100us' if g<1e5 else '0.1-0.5ms' if g<5e5 else '0.5-1ms' if g<1e6 else '>1ms'
    b[k]+=1; t[k]+=g
for k in ['<10us','10-50us','50-100us','0.1-0.5ms','0.5-1ms','>1ms']: print('  gap %-10s n=%6d  idle %6.1f ms (%.1f%% of window)'%(k,b[k],t[k]/1e6,100*t[k]/(w1-w0)))
d=sorted(e-b_ for _,b_,e in v); print('  exec duration median %.3f ms, p90 %.3f, max %.2f; under 0.1 ms: %d of %d'%(d[len(d)//2]/1e6,d[int(len(d)*.9)]/1e6,d[-1]/1e6,sum(x<1e5 for x in d),len(d)))
