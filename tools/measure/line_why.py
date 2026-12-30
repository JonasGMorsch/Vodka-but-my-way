"""Why the chain's jobs still stand in line (12/26): for each, from put to begin: until any worker began or ended anything it could have taken (nobody came), workers
free but late, all busy, or others taken first. All 13 workers count for both queues with ALL=1. usage: line_why.py <jobs.bin> [ALL]"""
import sys,io,contextlib
ALL=len(sys.argv)>2; f=__file__
src=open(f.replace('line_why.py','job_order.py'),encoding='utf-8').read(); sys.argv=['x',sys.argv[1]]; __file__=f.replace('line_why.py','job_order.py')
with contextlib.redirect_stdout(io.StringIO()): exec(src)
z=hz/1e3*turns; wk=Co.defaultdict(list); qs=Co.defaultdict(Co.Counter)
for r in S: wk[int(r[6])].append((int(r[0]),int(r[1]))); qs[int(r[6])][int(r[5])>>8&255]+=1
can=lambda q:[t for t,c in qs.items() if (c[q]>.002*sum(c.values()) if not ALL else (c[0]+c[1]>.5*sum(c.values()) if q<2 else c[q]>0))]
IV={t:[x[0] for x in v] for t,v in wk.items()}
def busy(t,at):
    i=bisect.bisect_right(IV[t],at)-1; return i>=0 and wk[t][i][1]>at
T=Co.Counter(); H=Co.Counter(); HN=Co.Counter(); byfree=Co.Counter(); order=Co.Counter()
for a,b,cur,k in CH:
    d=(b-a)/us; h='<5' if d<5 else '5-10' if d<10 else '10-20' if d<20 else '20-50' if d<50 else '50-200' if d<200 else '>200'
    H[h]+=b-a; HN[h]+=1; q=int(cur[5])>>8&255; ts=can(q); 
    n=sum(not busy(t,a+int(us)) for t in ts); m=0
    i=bisect.bisect_right(sf,a); j=bisect.bisect_left(sf,b); m=sum(1 for x in range(i,j) if int(S[x][6]) in ts)
    byfree['%s; %s'%('nobody free' if n==0 else 'one or two free' if n<3 else 'three and more free','others begun first' if m else 'the next begun')]+=b-a
print('in line %.2f ms a turn. by length: '%(sum(H.values())/z)+'  '.join('%s us: %.2f (%.0f jobs)'%(k,H[k]/z,HN[k]/turns) for k in('<5','5-10','10-20','20-50','50-200','>200')))
print('  '+'\n  '.join('%.2f %s'%(v/z,k) for k,v in byfree.most_common()))
