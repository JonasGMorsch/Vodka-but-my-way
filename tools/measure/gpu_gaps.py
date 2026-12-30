"""Why each queue of the card stands still (12/26). usage: gpu_gaps.py <…-dxg.gz (DxgKrnl lines of xperf -a dumper)>
A gap of the game's main queue is split at the moment its next work was handed in: before = the CPU was late, after = it waited on the card (a fence of another queue) or in Windows."""
import sys,gzip,collections as C
E=[];N={}
for l in gzip.open(sys.argv[1],'rt',encoding='utf-8',errors='replace'):
    if 'QueuePacket/win:' not in l[:60]: continue
    p=[x.strip() for x in l.split(',')]
    if not p[1].isdigit() or len(p)<12: continue
    k=p[0].split('/')[1:]; E.append((int(p[1]),k[0],k[1].split(':')[1],p[2],p[9],p[10],p[11]))
run={};sub={};wait={};iv=C.defaultdict(list);W=C.defaultdict(list);pres=[]
for t,w,o,pr,c,ty,sq in E:
    if w=='PresentQueuePacket' and o=='Start' and 'larp' in pr: pres.append(t)
    if w!='QueuePacket': continue
    if o=='Start' and 'larp' in pr: N[c]=pr
    if ty=='0':
        if o=='Start': sub[c,sq]=t
        elif o=='Info': run.setdefault((c,sq),t)
        elif (c,sq) in run: iv[c].append((run.pop((c,sq)),t,sub.get((c,sq))))
    else:
        if o=='Start': wait[c,sq]=(t,ty)
        elif o=='Stop' and (c,sq) in wait: a,y=wait.pop((c,sq)); W[c,y].append((a,t))
a,b=min(pres),max(pres); T=(b-a)/1e6; F=len(pres)/2
def uni(v):
    o=[]
    for s,e in sorted((max(s,a),min(e,b)) for s,e,*_ in v if e>a and s<b):
        if o and s<=o[-1][1]: o[-1][1]=max(o[-1][1],e)
        else: o.append([s,e])
    return o
def length(v): return sum(e-s for s,e in v)
print('%.2f s, %.0f real frames, %.1f a second, %.1f ms each'%(T,F,F/T,1e3*T/F))
Q=sorted((c for c in iv if c in N),key=lambda c:-length(uni(iv[c])))
for c in Q[:7]: print('  queue %s busy %5.1f%% = %5.2f ms a frame, %5.1f packets a frame; other packets %s'%(c[-8:],100*length(uni(iv[c]))/(b-a),length(uni(iv[c]))/1e3/F,len(iv[c])/F,{y:'%.1f'%(len(v)/F) for (d,y),v in W.items() if d==c}))
allq=uni([x for c in Q for x in iv[c]]); print('  some queue of the game busy %.1f%%; all still %.2f ms a frame'%(100*length(allq)/(b-a),(b-a-length(allq))/1e3/F))
m=Q[0]; v=sorted(x for x in iv[m] if a<x[0]<b); end=v[0][1]; late=onc=0; L=[];K=[]
oth=uni([x for c in Q[1:] for x in iv[c]])
import bisect
S0=[s for s,_ in oth]
def cover(s,e):
    i=max(0,bisect.bisect_right(S0,s)-1); t=0
    while i<len(oth) and oth[i][0]<e: t+=max(0,min(e,oth[i][1])-max(s,oth[i][0])); i+=1
    return t
co=cl=0
for s,e,q in v[1:]:
    if s>end:
        q=q or s; x=max(0,min(q,s)-end); y=(s-end)-x; late+=x; onc+=y; cl+=cover(end,end+x); co+=cover(end+x,s)
        L.append((x,end)); K.append((y,end+x))
    end=max(end,e)
print('main queue %s still: %.2f ms a frame before its next work was handed in (other queues busy in %.2f of it), %.2f ms after it (busy in %.2f)'%(m[-8:],late/1e3/F,cl/1e3/F,onc/1e3/F,co/1e3/F))
for n,Z in (('not handed in yet',L),('handed in, waiting',K)):
    print('  '+n+': '+', '.join('over %.1f ms %.1f a frame = %.2f ms'%(g,sum(x>g*1e3 for x,_ in Z)/F,sum(x for x,_ in Z if x>g*1e3)/1e3/F) for g in (0,.1,.3,1,3)))
