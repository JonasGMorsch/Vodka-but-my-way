"""The late chain jobs one by one (12/26): what every worker did from the put to the begin. Sums by cause: a worker of that queue was in no job and yet none took
it, though others were begun meanwhile (then: what), or none began anything (then: nobody came). usage: job_cases.py <jobs.bin> [cases=6]"""
import sys,io,contextlib
N=int(sys.argv[2]) if len(sys.argv)>2 else 6
src=open(__file__.replace('job_cases.py','job_order.py'),encoding='utf-8').read(); sys.argv=['x',sys.argv[1]]; g={'__file__':__file__.replace('job_cases.py','job_order.py')}
with contextlib.redirect_stdout(io.StringIO()): exec(src,g)
P,puts,CH,hz,turns,nm,bisect,Co,S,sf,main,R,running=[g[k] for k in('P','puts','CH','hz','turns','nm','bisect','Co','S','sf','main','R','running')]; us=hz/1e6; z=hz/1e3*turns
base={}
for r in P:
    k=(int(r[5])>>8)&255; base[k]=min(base.get(k,1<<63),int(r[1]))
wk=Co.defaultdict(list); qs=Co.defaultdict(Co.Counter)
for r in S: wk[int(r[6])].append(r); qs[int(r[6])][int(r[5])>>8&255]+=1
IV={t:[int(r[0]) for r in v] for t,v in wk.items()}
def state(t,at):
    i=bisect.bisect_right(IV[t],at)-1
    if i>=0 and int(wk[t][i][1])>at: return wk[t][i]
cause=Co.Counter(); put=Co.Counter(); taker=Co.Counter(); shown=0; gap=[]
for a,b,cur,k in CH:
    d=b-a
    if d<50*us: continue
    q=int(cur[5])>>8&255; ts=[t for t in qs if qs[t][q]>.002*sum(qs[t].values())]
    p=puts[int(cur[2])]; i=bisect.bisect_right(p,(int(cur[0]),1<<60))-1; r=P[p[i][1]]; who=int(r[6]); byjob=running(who,a) if a==int(r[0]) else None
    put['by main' if who==main else 'inside a job' if byjob is not None else 'by a worker between jobs' if who in wk else 'by another thread']+=d
    t=int(cur[6]); j=bisect.bisect_left(IV[t],int(cur[0])); prev=int(wk[t][j-1][1]) if j else 0
    came=prev<=a  # its taker was in no job when it was put
    idle=[x for x in ts if state(x,a+2*us) is None]
    taker[('the taker was free all the time' if came else 'the taker came out of a job')+(', others free too' if len(idle)>(1 if came else 0) else ', nobody else free' if came or not idle else ', yet %s free'%('one was' if len(idle)==1 else 'some were'))]+=d
    if came: gap.append(d)
    if shown<N and d>150*us and idle:
        shown+=1; print('\n%s, queue %d prio %d%s, in line %.0f us, put %s; taker %d (last out of a job %.0f us before the put)'%(nm(cur),q,int(cur[5])>>16&255,' (put up)' if int(r[1])!=base[q] else '',d/us,'by main' if who==main else 'inside '+nm(byjob) if byjob is not None else 'by worker %d'%who,t,(a-prev)/us))
        for x in ts:
            s=state(x,a+2*us); i=bisect.bisect_right(IV[x],a+2*us); n=wk[x][i] if i<len(wk[x]) else None
            print('   %6d  %-34s then %-28s at %+6.0f us'%(x,'in %s for %.0f us more'%(nm(s),(int(s[1])-a)/us) if s is not None else 'in no job',nm(n) if n is not None else '-',(int(n[0])-a)/us if n is not None else 0))
T=sum(put.values()); print('\nchain jobs in line 50 us and more: %.2f ms a turn'%(T/z)); 
for n,C in(('put',put),('taken',taker)): print(' %s: '%n+'; '.join('%s %.0f%%'%(a,100*c/T) for a,c in C.most_common()))
gap.sort(); print(' free taker: n %d a turn %.1f, median %.0f us'%(len(gap),len(gap)/turns,gap[len(gap)//2]/us if gap else 0))
