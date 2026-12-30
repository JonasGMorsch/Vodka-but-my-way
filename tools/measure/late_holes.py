"""Holes of the game's main queue whose next work was handed in late: who hands in, and what that thread ran and waited for, chained to who woke it (12/26).
usage: late_holes.py <...-dxg.gz> <pack.pkl> [least ms=4] [rows=8]"""
import sys,gzip,pickle,re,bisect,collections as C
least=float(sys.argv[3]) if len(sys.argv)>3 else 4; rows=int(sys.argv[4]) if len(sys.argv)>4 else 8
D=pickle.load(open(sys.argv[2],'rb')); F,st,N,cs,rd=D['F'],D['st'],D['names'],D['cs'],D['rd']
start=C.defaultdict(list); run={}; iv=C.defaultdict(list); game=set()
for l in gzip.open(sys.argv[1],'rt',encoding='utf-8',errors='replace'):
    if 'QueuePacket/win:' not in l[:60] or 'Paging' in l[:60] or 'Present' in l[:60]: continue
    p=[x.strip() for x in l.rstrip().split(',')]
    if len(p)<12 or not p[1].isdigit(): continue
    t,k,a=int(p[1]),p[0].split(':')[-1],p[9:]
    if k=='Start':
        if 'larp' in p[2]: game.add(a[0]); start[a[0]].append((t,int(p[3])))
    elif k=='Info': run.setdefault((a[0],a[2]),(t,a[1]))   # (first time: 12/26, cut-off packets are given out again)
    elif k=='Stop':
        r=run.pop((a[0],a[2]),None)
        if r and a[1] in('0','3'): iv[a[0]].append((r[0],t))
def union(v):
    o=[]
    for a,b in sorted(v):
        if o and a<=o[-1][1]: o[-1][1]=max(o[-1][1],b)
        else: o.append([a,b])
    return o
main=max((q for q in iv if q in game),key=lambda q:sum(b-a for a,b in union(iv[q]))); U=union(iv[main]); S=sorted(start[main])
# per thread: when it was switched in and out (cs: time, new, old, cpu, old's state)
sw=C.defaultdict(list)
for c in cs: sw[c[1]].append((c[0],1,None)); sw[c[2]].append((c[0],0,c[4]))
ready=C.defaultdict(list)
for r in rd: ready[r[2]].append((r[0],r[1]))
def short(f):
    f=f.replace('larp-134-v6.exe!',''); q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return f[-46:]
def stack(t,tid,n=5):
    s=st.get((t,tid)) or []
    fs=[short(F[i]) for i in s]; own=[f for f in fs if not re.search(r'ntoskrnl|ntdll|KERNELBASE|^std|sys::',f)]
    return ' < '.join(own[:n])
H=[]
for a,b in zip(U,U[1:]):
    i=bisect.bisect(S,(a[1]-50,0)); nxt=S[i] if i<len(S) else None
    if nxt and (min(nxt[0],b[0])-a[1])/1e3>=least: H.append(((nxt[0]-a[1])/1e3,a[1],nxt[0],nxt[1]))
H.sort(reverse=True); print(f'{len(H)} holes with work {least} ms late or more, {sum(h[0] for h in H):.0f} ms')
sums=C.Counter()
def chain(tid,A,B,depth,out):
    """What tid did in A..B; its longest sleep is followed to who ended it."""
    ev=[e for e in sw.get(tid,[]) if A-60000<=e[0]<=B]; on=0; last=A; state=None; ran=0; sleeps=[]
    for t,isin,why in ev:
        if t<A: state=(isin,t,why); continue
        if state and state[0]: ran+=t-max(A,state[1])
        elif state: sleeps.append((t-max(A,state[1]),state[1],t,state[2]))
        state=(isin,t,why)
    if state and state[0]: ran+=B-max(A,state[1])
    elif state: sleeps.append((B-max(A,state[1]),state[1],B,state[2]))
    smp=C.Counter(stack(t,x,3) for t,x in SM.get(tid,[]) if A<=t<=B)
    out.append(f"{'   '*depth}{N.get(tid,tid)} ({tid}) ran {ran/1e3:.1f} of {(B-A)/1e3:.1f} ms: "+'; '.join(f'{n}x {s[:120]}' for s,n in smp.most_common(2)))
    if ran>=(B-A)/2: sums[('runs',N.get(tid,'?'),smp.most_common(1)[0][0][:110] if smp else '?')]+=ran/1e3
    if sleeps:
        d,a,b,why=max(sleeps)
        if d>500:
            out.append(f"{'   '*depth}   slept {d/1e3:.1f} at {stack(b,tid,4)[:200]}")
            r=[x for x in ready.get(tid,[]) if a<=x[0]<=b+5]
            if ran<(B-A)/2: sums[('sleeps',N.get(tid,'?'),stack(b,tid,3)[:110])]+=d/1e3
            if r and depth<4 and r[-1][1] not in(0,tid): chain(r[-1][1],max(A,a),b,depth+1,out)
SM=C.defaultdict(list)
for t,x in D['sm']: SM[x].append((t,x))
for n,(ms,A,B,tid) in enumerate(H):
    out=[]; chain(tid,A,B,0,out)
    if n<rows: print(f'\n{ms:.1f} ms at {A/1e6:.3f} s'); print('\n'.join(x[:330] for x in out))
print('\nover all of them, ms:'); [print(f'  {v:6.1f}  {k}') for k,v in sums.most_common(16)]
