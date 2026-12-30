"""The card in a time window (12/26): per queue what ran and when, long packets, and waits. usage: card_window.py <dxg.gz> <A s> <B s> [least ms=1.5]"""
import sys,gzip,collections as C
A,B=float(sys.argv[2])*1e6,float(sys.argv[3])*1e6; least=float(sys.argv[4]) if len(sys.argv)>4 else 1.5
run={}; iv=[]; own={}; start={}; W=[]; page=C.Counter()
for l in gzip.open(sys.argv[1],'rt',encoding='utf-8',errors='replace'):
    p=[x.strip() for x in l.rstrip().split(',')]
    if len(p)<10 or not p[1].isdigit(): continue
    t,k,proc,tid,a=int(p[1]),p[0].split('/',1)[1],p[2],p[3],p[9:]
    if t<A-5e5 or t>B+2e5: continue
    if k=='QueuePacket/win:Start':
        if 'larp' in proc: own[a[0]]='game'
        elif a[0] not in own: own[a[0]]=proc.split('(')[0].strip() or 'Windows'
        start.setdefault((a[0],a[1] if len(a)>1 else ''),t); start.setdefault((a[0],a[2] if len(a)>2 else ''),t)
    elif k=='QueuePacket/win:Info': run.setdefault((a[0],a[2]),(t,a[1]))
    elif k=='QueuePacket/win:Stop':
        r=run.pop((a[0],a[2]),None)
        if r and t>A and r[0]<B: iv.append((r[0],t,a[0],a[1],a[2]))
    elif A<=t<=B: page[(k,proc.split('(')[0].strip())]+=1
Q=C.defaultdict(list)
for a,b,q,ty,seq in iv: Q[q].append((a,b,ty,seq))
def union(v):
    o=[]
    for a,b,*_ in sorted(v):
        a,b=max(a,A),min(b,B)
        if b<=a: continue
        if o and a<=o[-1][1]: o[-1][1]=max(o[-1][1],b)
        else: o.append([a,b])
    return o
for q,v in sorted(Q.items(),key=lambda x:-sum(b-a for a,b in union(x[1])))[:9]:
    ty=C.Counter(x[2] for x in v); print(f'queue {q[-8:]} {own.get(q,"?"):14s} busy {sum(b-a for a,b in union(v))/1e3:6.1f} of {(B-A)/1e3:.0f} ms, packets {len(v)} kinds {dict(ty)}')
print('longest packets (kind 0/3 = run, 1/2 = signal/wait on the queue):')
for a,b,q,ty,seq in sorted(iv,key=lambda x:x[0]-x[1])[:400]:
    if (b-a)/1e3>=least: W.append((a,b,q,ty,seq))
for a,b,q,ty,seq in sorted(W)[:90]: print(f'  {a/1e6:.4f}..{b/1e6:.4f} {(b-a)/1e3:6.1f} ms {own.get(q,"?")[:12]:12s} {q[-8:]} kind {ty} #{seq} handed in {start.get((q,seq),0)/1e6:.4f}')
print(page.most_common(8))
