"""12/27: do two queues of the game's share one engine of the card? For each queue: how long its work was in line though nothing of its own ran, and who ran on the other queues meanwhile;
and for each pair how long both ran at once against what chance would give. usage: same_engine.py <dxg.gz>
(A packet: Start = given to Windows, Info = it runs on the card, Stop = done. Kinds: 0 work, others waits and signals.)"""
import sys,gzip,collections as C,numpy as np,bisect
sub={};run={};R=C.defaultdict(list);Q=C.defaultdict(list);pres=[];kinds=C.defaultdict(C.Counter)
for l in gzip.open(sys.argv[1],'rt',encoding='utf-8',errors='replace'):
    if 'QueuePacket/win:' not in l[:60] or 'Unwait' in l[:60] or 'Paging' in l[:60]: continue
    p=[x.strip() for x in l.split(',')]
    if not p[1].isdigit() or len(p)<12 : continue
    w,o=p[0].split('/')[1],p[0].split('/')[2].split(':')[1]; t,pr,c,ty,sq=int(p[1]),p[2],p[9],p[10],p[11]
    if w=='PresentQueuePacket':
        if o=='Start' and 'larp' in pr: pres.append(t)
        continue
    if o=='Start':
        if 'larp' in pr: sub[c,sq]=(t,ty); kinds[c][ty]+=1
    elif o=='Info': run.setdefault((c,sq),t)
    elif (c,sq) in sub:
        s,k=sub.pop((c,sq)); b=run.pop((c,sq),None)
        if k=='0' and b is not None: R[c].append((b,t)); Q[c].append((s,b,t))
def union(v):
    o=[]
    for s,e in sorted(v):
        if o and s<=o[-1][1]: o[-1][1]=max(o[-1][1],e)
        else: o.append([s,e])
    return o
U={c:union(v) for c,v in R.items() if len(v)>50}; T0=min(u[0][0] for u in U.values()); T1=max(u[-1][1] for u in U.values()); S=T1-T0
n=max(1,len(pres)//2); print('%.1f s, about %d real frames; queues of the game with work: %d'%(S/1e6,n,len(U)))
B={c:sum(e-s for s,e in u) for c,u in U.items()}; order=sorted(U,key=lambda c:-B[c]); nm={c:'q%d'%i for i,c in enumerate(order)}
def both(a,b):
    i=j=0;z=0
    while i<len(a) and j<len(b):
        z+=max(0,min(a[i][1],b[j][1])-max(a[i][0],b[j][0]))
        if a[i][1]<b[j][1]: i+=1
        else: j+=1
    return z
for c in order: print(' %s %s: %.2f ms a frame in %.1f pieces; longest piece %.2f ms'%(nm[c],c[-8:],B[c]/1e3/n,len(R[c])/n,max(e-s for s,e in U[c])/1e3))
print('ran at once, ms a frame (what chance would give):')
for i,a in enumerate(order):
    for b in order[i+1:]: print('  %s and %s: %.3f (%.3f)'%(nm[a],nm[b],both(U[a],U[b])/1e3/n,B[a]*B[b]/S/1e3/n))
print('in line: given to Windows and the one before it on its queue done, but it did not run yet')
for c in order:
    q=sorted(Q[c],key=lambda x:x[1]); W=[]; end=0
    for s,b,t in q:
        a=max(s,end)
        if b-a>50: W.append([a,b])
        end=max(end,t)
    W=union(W); tot=sum(e-s for s,e in W)
    print('  %s: %.2f ms a frame, %d times, median %.2f ms, p90 %.2f | who ran in it: %s'%(nm[c],tot/1e3/n,len(W),np.median([e-s for s,e in W] or [0])/1e3,np.percentile([e-s for s,e in W] or [0],90)/1e3,', '.join('%s %.0f%%'%(nm[d],100*both(W,U[d])/max(1,tot)) for d in order if d!=c)))
