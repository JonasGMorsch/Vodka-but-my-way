"""While the submit threads wait inside a function (its CSwitch-in stack holds PATTERN), how many of the `larp-list` threads run? (12/23)
Grep the dump first: Stack lines with the function, CSwitch lines and thread lines of the process.
usage: py -3.11 -I xperf_wait_overlap.py <stack lines> <cs.txt> <thr.txt> <pattern> [worker prefix=larp-list]"""
import sys,collections,bisect,statistics as S
dump,cs,thr,pat=sys.argv[1:5]; pre=sys.argv[5] if len(sys.argv)>5 else 'larp-list'
name={}
for l in open(thr,encoding='utf-8',errors='replace'):
    p=[x.strip() for x in l.split(',')]; name[p[3]]=p[-1].strip('"')
W={t for t,n in name.items() if n.startswith(pre)}
on={}; run=collections.defaultdict(list)
for l in open(cs,encoding='utf-8',errors='replace'):
    p=l.split(',',10); t=int(p[1]); new=p[3].strip(); old=p[9].strip()
    if old in W and old in on: run[old].append((on.pop(old),t))
    if new in W and 'larp-134-v6' in p[2]: on[new]=t
hit=set()
for l in open(dump,encoding='utf-8',errors='replace'):
    if pat in l: p=l.split(',',3); hit.add((p[1].strip(),p[2].strip()))
waits=[]
for l in open(cs,encoding='utf-8',errors='replace'):
    p=l.split(',',9)
    if (p[1].strip(),p[3].strip()) in hit and 'larp-134-v6' in p[2] and int(p[6])>50: t,w=int(p[1]),int(p[6]); waits.append((t-w,t,p[3].strip()))
ev=sorted([(a,1) for r in run.values() for a,b in r]+[(b,-1) for r in run.values() for a,b in r])
def busy(a,b):
    i=bisect.bisect_left(ev,(a,-2)); n=base[i]; last=a; h=collections.Counter()
    while i<len(ev) and ev[i][0]<b: h[n]+=ev[i][0]-last; last=ev[i][0]; n+=ev[i][1]; i+=1
    h[n]+=b-last; return h
base=[0]
for _,d in ev: base.append(base[-1]+d)
tot=collections.Counter(); byt=collections.Counter()
for a,b,t in waits: tot.update(busy(a,b)); byt[name.get(t,'?')+' '+t]+=b-a
T=sum(tot.values()); span=(ev[-1][0]-ev[0][0])
print('%s: %d waits, %.1f ms/s waited, p50 %.2f p90 %.2f ms'%(pat,len(waits),T/span*1e3,S.median(b-a for a,b,_ in waits)/1e3,sorted(b-a for a,b,_ in waits)[int(len(waits)*.9)]/1e3))
print('waiting threads:',[(k,'%.0f ms/s'%(v/span*1e3)) for k,v in byt.most_common(6)])
print('workers on a core during those waits:',' '.join('%d:%.0f%%'%(k,100*v/T) for k,v in sorted(tot.items())))
al=busy(ev[0][0],ev[-1][0]); print('workers on a core, all the time:    ',' '.join('%d:%.0f%%'%(k,100*v/span) for k,v in sorted(al.items())))
print('each worker busy:',' '.join('%s %.0f%%'%(name[t],100*sum(b-a for a,b in r)/span) for t,r in sorted(run.items(),key=lambda x:name[x[0]])))
