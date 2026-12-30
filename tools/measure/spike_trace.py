"""12/27: single long real frames of a trace against those around: what each queue does in them and how much of it lies over the main queue's work; other processes too. Cut at every second present.
usage: spike_trace.py <dxg.gz> [more ms than around=4]"""
import sys,gzip,bisect,collections as C,numpy as np
need=float(sys.argv[2])*1e3 if len(sys.argv)>2 else 4000; run={};iv=C.defaultdict(list);pres=[];who=C.defaultdict(C.Counter);sub={}
for l in gzip.open(sys.argv[1],'rt',encoding='utf-8',errors='replace'):
    if 'QueuePacket/win:' not in l[:60] or 'Unwait' in l[:60]: continue
    p=[x.strip() for x in l.split(',')]
    if not p[1].isdigit() or len(p)<12: continue
    k=p[0].split('/')[1:]; w,o=k[0],k[1].split(':')[1]; t,pr,c,ty,sq=int(p[1]),p[2],p[9],p[10],p[11]
    if w=='PresentQueuePacket' and o=='Start' and 'larp' in pr: pres.append(t)
    if w!='QueuePacket': continue
    if o=='Start': sub[c,sq]=t; who[c][pr.split(' ')[0].split('(')[0].strip()]+=1
    elif o=='Info': run.setdefault((c,sq),t)
    elif (c,sq) in run: iv[c,ty].append((run.pop((c,sq)),t))
def union(v):
    o=[]
    for s,e in sorted(v):
        if o and s<=o[-1][1]: o[-1][1]=max(o[-1][1],e)
        else: o.append([s,e])
    return o
U={c:union(v) for c,v in iv.items()}
def busy(c,a,b): return sum(max(0,min(e,b)-max(s,a)) for s,e in U[c] if e>a and s<b)/1e3
P=sorted(pres); best=min((0,1),key=lambda o:np.var(np.diff(P[o::2])[:300])); P=np.array(P[best::2]); d=np.diff(P); n=len(d); loc=np.array([np.median(d[max(0,i-12):i+13]) for i in range(n)])
S=[i for i in range(14,n-14) if need<d[i]-loc[i]<30000 and d[i]==d[i-3:i+4].max()]; print('%d frames of %.1f ms, %d single long ones of %.1f against %.1f around'%(n,np.median(d)/1e3,len(S),d[S].mean()/1e3,loc[S].mean()/1e3))
R=[]
for c in U:
    B=np.array([busy(c,P[i],P[i+1]) for i in range(n)]); num=np.histogram([s for s,_ in iv[c]],np.r_[P])[0]
    lon=np.mean([B[i] for i in S]); ar=np.mean([B[k] for i in S for k in list(range(i-10,i-2))+list(range(i+3,i+11))]); a2=np.mean([num[i] for i in S]); b2=np.mean([num[k] for i in S for k in list(range(i-10,i-2))+list(range(i+3,i+11))])
    pre=np.mean([B[i-1] for i in S]); R.append((lon-ar,c,ar,lon,b2,a2,pre))
for x in sorted(R,key=lambda x:-abs(x[0])):
    if abs(x[0])>.04 or x[2]>.3: print('  %+.2f ms (around %.2f, in it %.2f, the one before %.2f; packets %.1f -> %.1f) queue %s kind %s %s'%(x[0],x[2],x[3],x[6],x[4],x[5],x[1][0][-8:],x[1][1],who[x[1][0]].most_common(1)[0][0] if who[x[1][0]] else ''))
