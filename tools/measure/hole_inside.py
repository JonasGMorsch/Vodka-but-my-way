"""What Windows and the card do in long holes of the game's main queue (12/26). usage: hole_inside.py <...-dxg.gz> [least ms=8] [rows=6]
Per hole: packets of every process and queue that ran in it, paging work by kind, and when the main queue's next work was handed in, made ready and run."""
import sys,gzip,collections as C
least=float(sys.argv[2]) if len(sys.argv)>2 else 8; rows=int(sys.argv[3]) if len(sys.argv)>3 else 6
E=[]; heads={}
for l in gzip.open(sys.argv[1],'rt',encoding='utf-8',errors='replace'):
    p=[x.strip() for x in l.rstrip().split(',')]
    if len(p)<10: continue
    if not p[1].isdigit(): heads.setdefault(p[0],[]).append(p[9:]); continue
    E.append((int(p[1]),p[0].split('/',1)[1],p[2],p[3],p[9:]))
print('events:',C.Counter(e[1] for e in E).most_common(12))
run={}; iv=C.defaultdict(list); own={}
for t,k,proc,tid,a in E:
    if k=='QueuePacket/win:Start':
        if 'larp' in proc: own[a[0]]='game'
        elif 'System' in proc: own.setdefault(a[0],'Windows')
        else: own.setdefault(a[0],proc.split('.')[0])
    elif k=='QueuePacket/win:Info': run.setdefault((a[0],a[2]),(t,a[1]))
    elif k=='QueuePacket/win:Stop':
        r=run.pop((a[0],a[2]),None)
        if r and a[1] in('0','3'): iv[a[0]].append((r[0],t))
def union(v):
    o=[]
    for a,b in sorted(v):
        if o and a<=o[-1][1]: o[-1][1]=max(o[-1][1],b)
        else: o.append([a,b])
    return o
game=[q for q in iv if own.get(q)=='game']; main=max(game,key=lambda q:sum(b-a for a,b in union(iv[q]))); U=union(iv[main])
H=sorted(((b[0]-a[1])/1e3,a[1],b[0]) for a,b in zip(U,U[1:]))[::-1]; H=[h for h in H if h[0]>=least]
print(f'{len(H)} holes over {least} ms, {sum(h[0] for h in H):.0f} ms in all')
tot=C.Counter()
for n,(ms,A,B) in enumerate(H):
    w={}
    for q,v in iv.items():
        x=sum(max(0,min(b,B)-max(a,A)) for a,b in union(v))/1e3
        if x>.05 and q!=main: w[(own.get(q,'?'),q[-8:])]=x; tot[own.get(q,'?')]+=x
    ev=C.Counter((k,proc.split('(')[0].strip()) for t,k,proc,tid,a in E if A<=t<=B)
    if n<rows:
        print(f'\n{ms:.1f} ms at {A/1e6:.3f} s'); print('   on the card:',{k:round(v,1) for k,v in sorted(w.items(),key=lambda x:-x[1])})
        print('   events:',ev.most_common(9))
        for t,k,proc,tid,a in E:
            if A-3000<=t<=B+200 and a and main in a[:2] and k!='QueuePacket/win:Stop': print(f'     {(t-A)/1e3:+7.2f} {k} {tid} {a[1:7]}')
print('\nin all holes, ms on the card:',{k:round(v) for k,v in tot.most_common()})
