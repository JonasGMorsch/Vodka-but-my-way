"""How long the game's queues stand at waits for a fence, by fence, and who signals it (12/26). usage: queue_waits.py <...-dxg.gz>
Counts only the time in which the waiting queue had nothing of its own running before the wait (a hole), per fence; then the slowest signals."""
import sys,gzip,collections as C
E=[]
for l in gzip.open(sys.argv[1],'rt',encoding='utf-8',errors='replace'):
    if 'QueuePacket/win:' not in l[:60] or 'Paging' in l[:60] or 'Present' in l[:60]: continue
    p=[x.strip() for x in l.rstrip().split(',')]
    if len(p)<11 or not p[1].isdigit(): continue
    E.append((int(p[1]),p[0].split(':')[-1],p[2],p[9:]))
info=C.defaultdict(list); stop={}; W=[]; S=C.defaultdict(list); subm={}; ptr={}
last=C.defaultdict(int) # end of the last work of a queue
runs=C.defaultdict(list)
for t,k,proc,a in E:
    if k=='Start':
        if len(a)>=6 and a[2]=='4' and a[3].startswith('0xffff'): W.append([t,a[0],a[1],a[3],int(a[4]) if a[4].isdigit() else -1]); ptr[(a[0],a[1])]=W[-1]
        elif len(a)>=6 and a[4].startswith('[') : S[(a[4].strip('[]'),int(a[5].strip('[]')) if a[5].strip('[]').isdigit() else -1)].append((t,a[0],a[1]))
    elif k=='Stop': stop[(a[0],a[2])]=t
    elif k=='Info' and a[1] in('0','3'): runs[a[0]].append((t,a[2]))
T=(E[-1][0]-E[0][0])/1e6
work={q:sorted((r,stop.get((q,n),r)) for r,n in v) for q,v in runs.items()}
import bisect
tot=C.defaultdict(lambda:[0,0,0,0]); worst=[]
for t,q,n,f,v in W:
    end=stop.get((q,n))
    if not end: continue
    w=work.get(q,[]); i=bisect.bisect(w,(t,1e18)); 
    j=bisect.bisect(w,(end,1e18)); before=max([b for a,b in w[max(0,j-6):j] if a<end] or [t]); held=max(0,end-max(t,before))/1e3
    x=tot[(q[-8:],f[-8:])]; x[0]+=held; x[1]+=1; x[2]+=held>.3; x[3]=max(x[3],held)
    if held>4:
        s=S.get((f,v)) or next((S[k] for k in S if k[0]==f and k[1]>=v),None); worst.append((held,t,f[-8:],v,s and s[0]))
print(f'{T:.1f} s'); print('queue     fence      ms held  a second  waits  over .3 ms  longest')
for (q,f),x in sorted(tot.items(),key=lambda x:-x[1][0])[:12]: print(f'{q}  {f}  {x[0]:8.1f}  {x[0]/T:7.1f}  {x[1]:5}  {x[2]:5}  {x[3]:8.1f}')
print('\nthe longest: held, at s, fence, value; its signal was handed in (ms after the wait) on queue')
for h,t,f,v,s in sorted(worst,reverse=True)[:14]: print(f'{h:6.1f}  {t/1e6:7.3f}  {f} {v}  {(s[0]-t)/1e3 if s else 0:+7.1f}  {s[1][-8:] if s else "?"}')
