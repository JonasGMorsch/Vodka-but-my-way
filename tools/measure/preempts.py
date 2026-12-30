"""Packets the card was given twice: it was taken off them (12/26). usage: preempts.py <dxg.gz> [A s] [B s]
Per queue of the game: how often a frame, how long from the last other end of that queue to the new begin, and which queues ran meanwhile."""
import sys,gzip,collections as C
f=sys.argv[1];A=float(sys.argv[2])*1e6 if len(sys.argv)>2 else 0;B=float(sys.argv[3])*1e6 if len(sys.argv)>3 else 1e18
first={};again=C.defaultdict(list);who={};pres=0;runs=C.defaultdict(list);T0=1e18;T1=0;done=C.defaultdict(list);flag=0
for l in gzip.open(f,'rt',encoding='utf-8',errors='replace'):
    h=l[:60]
    if 'QueuePacket/win:' not in h or 'Paging' in h or 'Unwait' in h: continue
    p=[x.strip() for x in l.rstrip().split(',')]
    if not p[1].isdigit(): continue
    t,k,a=int(p[1]),p[0].split(':')[-1],p[9:]
    if not A<=t<B: continue
    if 'Present' in h: pres+=k=='Start' and 'larp' in p[2]; continue
    T0,T1=min(T0,t),max(T1,t)
    if k=='Start': who.setdefault(a[0],p[2])
    elif k=='Info' and a[1]=='0':
        key=(a[0],a[2])
        if key in first: again[key].append(t)
        else: first[key]=t
    elif k=='Stop' and a[1]=='0':
        flag+=a[3]=='true'; done[a[0]].append(t); i=first.get((a[0],a[2]))
        if i: runs[a[0]].append(((again.get((a[0],a[2])) or [i])[-1],t))
n=pres/2; print(f'{n:.0f} real frames in {(T1-T0)/1e6:.1f} s; packets that ended "preempted": {flag/n:.2f} a frame')
import bisect
by=C.defaultdict(list)
for (q,s),ts in again.items():
    d=done[q]; i=bisect.bisect_left(d,ts[-1])-1; a=max(first[(q,s)],d[i] if i>=0 else 0); by[q].append((ts[-1]-a,a,ts[-1]))
for q,v in sorted(by.items(),key=lambda x:-sum(y[0] for y in x[1])):
    if 'larp' not in who.get(q,'larp'): continue
    o=C.Counter()
    for g,a,b in v:
        for r,w in runs.items():
            if r!=q: o[(r[-8:],who.get(r,'?')[:16])]+=sum(max(0,min(b,y)-max(a,x)) for x,y in w if y>a and x<b)
    v.sort(); print(f'queue {q[-8:]} {who.get(q)}: {len(v)/n:.2f} a frame, {sum(x[0] for x in v)/1e3/n:.2f} ms a frame, half over {v[len(v)//2][0]/1e3:.1f} ms; meanwhile ran '+', '.join(f'{k[0]} {k[1]} {c/1e3/n:.2f}' for k,c in o.most_common(5)))
