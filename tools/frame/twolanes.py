"""The frame dealt onto two queues: G (draws in their order, and compute) and A (compute only). usage: twolanes.py <list> <log> [raw]
Stretches (compute of one list that hangs together) move whole. Hand-over between queues costs HOP ms for the one that waits."""
import sys,io,contextlib,collections as C,heapq
src=open('critical.py',encoding='utf8').read().split("show('all',path())")[0]
exec(src.split('"""',2)[2])
RAW='raw' in sys.argv[3:]
# units: runs of consecutive compute of one list, split into connected parts; draws in groups of up to 60 of one list
U=[];cur=None
def flush(r):
    if not r: return
    p={k:k for k in r}
    def f(x):
        while p[x]!=x: p[x]=p[p[x]];x=p[x]
        return x
    lw_={}
    for k in r:
        for x in KR[k]|KW[k]:
            if x in lw_: p[f(k)]=f(lw_[x])
        for x in KW[k]: lw_[x]=k
    g=C.defaultdict(list)
    for k in r: g[f(k)].append(k)
    U.extend(('c',v) for v in g.values())
run=[];dr=[]
for k in range(n):
    if isd[k]:
        flush(run);run=[]
        if dr and (cmds[dr[-1]][0]!=cmds[k][0] or len(dr)>=60 or cmds[dr[-1]][1]!=cmds[k][1]): U.append(('d',dr));dr=[]
        dr.append(k)
    else:
        if dr: U.append(('d',dr));dr=[]
        if run and cmds[run[-1]][0]!=cmds[k][0]: flush(run);run=[]
        run.append(k)
flush(run); 
if dr: U.append(('d',dr))
U.sort(key=lambda u:u[1][0]); m=len(U); of={k:i for i,u in enumerate(U) for k in u[1]}; W=[sum(w[k] for k in u[1]) for u in U]
dep=[set() for _ in U]; lw={};lr=C.defaultdict(set); ld=None
for k in range(n):
    i=of[k]
    for x in KR[k]:
        if x in lw and lw[x]!=i: dep[i].add(lw[x])
    for x in KW[k]:
        if not RAW or x in KR[k]:
            if x in lw and lw[x]!=i: dep[i].add(lw[x])
            if not RAW: dep[i]|={q for q in lr[x] if q!=i}
        if x in lw and RAW and lw[x]!=i and isd[k]: pass
        lw[x]=i; lr[x]=set()
    for x in KR[k]: lr[x].add(i)
for i in range(m):
    if U[i][0]=='d':
        if ld is not None: dep[i].add(ld)
        ld=i
dep=[{q for q in d if q<i} for i,d in enumerate(dep)]
out=[[] for _ in U]
for i,d in enumerate(dep):
    for q in d: out[q].append(i)
tail=[0]*m
for i in range(m-1,-1,-1): tail[i]=W[i]+max((tail[j] for j in out[i]),default=0)
def sim(hop,least,eff):
    """eff: what a ms of A costs G's work while both run (0 = nothing, 1 = as if behind it)"""
    left=[len(d) for d in dep]; fin=[0]*m; lane=['']*m; ready=[i for i in range(m) if not left[i]]; t={'G':0.,'A':0.}; done=0; log=[]; busyA=[]
    while done<m:
        best=None
        for L in 'GA':
            for i in ready:
                if L=='A' and (U[i][0]=='d' or W[i]<least): continue
                s=max([t[L]]+[fin[q]+(hop if lane[q]!=L else 0) for q in dep[i]])
                key=(s,-tail[i],L)
                if best is None or key<best[0]: best=(key,i,L,s)
        _,i,L,s=best; e=s+W[i]
        if L=='G' : # slowed by what lies on A
            ov=sum(max(0,min(e,b)-max(s,a)) for a,b in busyA[-40:]); e+=ov*eff
        else: busyA.append((s,e))
        fin[i]=e;lane[i]=L;t[L]=e;ready.remove(i);done+=1;log.append((s,e,L,i))
        for j in out[i]:
            left[j]-=1
            if not left[j]: ready.append(j)
    return max(fin),log
print('units',m,'longest chain of units %.2f'%max(tail),'| sum %.2f'%sum(W))
for hop in(0.02,.1,.3):
    for least in(.05,.15,.3):
        f,l=sim(hop,least,.3); a=[x for x in l if x[2]=='A']; hops=sum(1 for i in range(m) for q in [0] if any((next(1 for _ in [0]) and False) for _ in ())) 
        print('hop %.2f least %.2f: %.2f ms, on A %.2f ms in %d'%(hop,least,f,sum(W[x[3]] for x in a),len(a)))
f,l=sim(.1,.15,.3); print('\nwhat goes on A (hop .1, least .15), and what G does meanwhile')
for s,e,L,i in l:
    if L!='A': continue
    g=C.Counter()
    for a,b,M,j in l:
        o=min(b,e)-max(a,s)
        if M=='G' and o>0: g['draws '+cmds[U[j][1][0]][1][5:22] if U[j][0]=='d' else cmds[U[j][1][0]][1][:26]]+=o
    k=U[i][1]; print('%5.2f-%5.2f %.2f ms %3d jobs list %2d %s ... %s | G: %s'%(s,e,W[i],len(k),cmds[k[0]][0],cmds[k[0]][1][:36],cmds[k[-1]][1][:30],', '.join('%s %.2f'%x for x in g.most_common(3))))
