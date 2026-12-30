"""What joining submissions could save the card (12/26). usage: gpu_join.py <...-dxg.gz>
For each packet of the game's main queue: how long after it the next was handed in, how far behind the card was then, and the still time between the two."""
import sys,gzip,collections as C
import re
E=[]
for l in gzip.open(sys.argv[1],'rt',encoding='utf-8',errors='replace'):
    if 'QueuePacket/win:' not in l[:60]: continue
    p=[x.strip() for x in l.split(',')]
    if p[1].isdigit() and len(p)>=12: k=p[0].split('/')[1:]; E.append((int(p[1]),k[0],k[1].split(':')[1],p[2],p[9],p[10],p[11]))
own=set();run={};sub={};iv=C.defaultdict(list);other=C.defaultdict(list);pres=[]
for t,w,o,pr,c,ty,sq in E:
    if w=='PresentQueuePacket' and o=='Start' and 'larp' in pr: pres.append(t)
    if w!='QueuePacket': continue
    if o=='Start' and 'larp' in pr: own.add(c)
    if o=='Start': other[c].append((t,ty))
    if ty!='0': continue
    if o=='Start': sub[c,sq]=t
    elif o=='Info': run.setdefault((c,sq),t)
    elif (c,sq) in run and (c,sq) in sub: iv[c].append((sub[c,sq],run.pop((c,sq)),t))
a,b=min(pres),max(pres);F=len(pres)/2
m=max(own,key=lambda c:sum(e-s for _,s,e in iv[c])); v=sorted(x for x in iv[m] if a<x[1]<b); print('%.0f frames, %.1f packets a frame on the main queue'%(F,len(v)/F))
print('order of the queue\'s own packets (0 work, others waits and signals):',C.Counter(y for _,y in other[m]).most_common(6))
seq=[y for _,y in sorted(other[m])]; between=C.Counter(); cur=[]
for y in seq:
    if y=='0': between[' '.join(cur) or 'nothing']+=1; cur=[]
    else: cur.append(y)
print('between two pieces of work:',[(k,round(n/F,1)) for k,n in between.most_common(6)])
tot=0; H=(0.1,0.25,0.5,1,2,4); got={h:[0,0.0] for h in H}; short=[0,0.0]
for x,y in zip(v,v[1:]):
    gap=max(0,y[1]-x[2]); ready=min(gap,max(0,y[1]-max(y[0],x[2]))); tot+=ready
    # x may be held back to y's hand-in only while the card has other work: it began no earlier than that
    for h in H:
        if y[0]-x[0]<=h*1e3 and y[0]<=x[1]: got[h][0]+=1; got[h][1]+=ready
print('still between pieces both handed in: %.2f ms a frame'%(tot/1e3/F))
for h in H: print('  joined if held at most %.2f ms, never starving the card: %4.1f a frame, %.2f ms of that'%(h,got[h][0]/F,got[h][1]/1e3/F))
