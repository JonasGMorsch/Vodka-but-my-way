"""How the card spends a window (12/26). usage: card_frame.py <dxg.gz> [A s] [B s]
Per queue: running and idle; then the frame as a whole: main queue running, only others running, nothing at all running, with whether main work was handed in.
Frames are counted by the presents of the game's queue (two pictures a real frame)."""
import sys,gzip,collections as C
f=sys.argv[1]; A=float(sys.argv[2])*1e6 if len(sys.argv)>2 else 0; B=float(sys.argv[3])*1e6 if len(sys.argv)>3 else 1e18
start={};run=C.defaultdict(list);open_={};who={};pres=C.Counter();T0=1e18;T1=0
for l in gzip.open(f,'rt',encoding='utf-8',errors='replace'):
    h=l[:60]
    if 'QueuePacket/win:' not in h or 'Paging' in h or 'Unwait' in h: continue
    p=[x.strip() for x in l.rstrip().split(',')]
    if len(p)<11 or not p[1].isdigit(): continue
    t,k,a=int(p[1]),p[0].split(':')[-1],p[9:]
    if 'Present' in h:
        if k=='Start' and A<=t<B: pres[p[2][:14]]+=1
        continue
    T0,T1=min(T0,t),max(T1,t)
    if k=='Start': start[(a[0],a[2] if len(a)>=10 else a[1])]=(t,a[1]); who.setdefault(a[0],p[2][:14])
    elif k=='Info' and a[1] in('0','3'): open_.setdefault((a[0],a[2]),t)   # (the first time: a packet cut off by a present is given out again)
    elif k=='Stop':
        i=open_.pop((a[0],a[2]),None); s=start.get((a[0],a[2]))
        if i is not None: run[a[0]].append((i,t,s[0] if s else i,s[1] if s else '?'))
A,B=max(A,T0),min(B,T1); game=max(((c,w) for w,c in pres.items() if 'larp' in w),default=(0,''))
def merged(v):
    o=[]
    for a,b in sorted((max(a,A),min(b,B)) for a,b in v if b>A and a<B):
        if o and a<=o[-1][1]: o[-1][1]=max(o[-1][1],b)
        else: o.append([a,b])
    return o
size=lambda m:sum(b-a for a,b in m)
gq={q:merged([(x[0],x[1]) for x in v]) for q,v in run.items() if 'larp' in who.get(q,'')}
main=max(gq,key=lambda q:size(gq[q])); every=merged([(x[0],x[1]) for v in run.values() for x in v])
n=game[0]/2 or 1; print(f'{(B-A)/1e6:.1f} s, presents {dict(pres)}, real frames {n:.0f} = {n/(B-A)*1e6:.1f} fps, {(B-A)/1e3/n:.1f} ms each')
for q,m in sorted(gq.items(),key=lambda x:-size(x[1]))[:6]:
    c=C.Counter(x[3] for x in run[q] if A<=x[0]<B); print(f'  queue {q[-8:]}: runs {size(m)/1e3/n:6.2f} ms a real frame, {len(run[q])/n:.1f} packets, kinds {dict(c.most_common(3))}')
# idle of the main queue, split
hand=sorted((x[2],x[0]) for x in run[main]); g=[(a[1],b[0]) for a,b in zip(gq[main],gq[main][1:])]
import bisect
ini={x[0]:x[2] for x in run[main]}; nothing=late=0; big=C.Counter(); ev=[(a,b) for a,b in every]; es=[a for a,b in ev]
def covered(a,b):
    i=max(0,bisect.bisect(es,a)-1); s=0
    while i<len(ev) and ev[i][0]<b: s+=max(0,min(b,ev[i][1])-max(a,ev[i][0])); i+=1
    return s
oth=0
for a,b in g:
    h=ini.get(b,b); nw=max(0,min(h,b)-a); late+=nw; nothing+=(b-a)-nw; oth+=covered(a,b); big[min(8,int((b-a)/1e3))]+=1
print(f'  main {main[-8:]}: idle {sum(b-a for a,b in g)/1e3/n:.2f} ms a real frame: nothing handed in {late/1e3/n:.2f}, handed in but not begun {nothing/1e3/n:.2f}; in {oth/1e3/n:.2f} of the idle time another queue ran')
print('  holes a real frame by length in ms: '+', '.join(f'{k}{"+" if k==8 else ""}: {v/n:.2f}' for k,v in sorted(big.items())))
