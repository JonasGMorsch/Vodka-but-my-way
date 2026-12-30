import csv,sys,collections as C,json,bisect
R='@WORK@/GTA6/PrivateBuildV8/cache/loop-fly/work/runs/'+sys.argv[1]+'/'
P=C.defaultdict(list)
for r in csv.DictReader(open(R+'presents.csv')): P[r['swap_chain']].append(int(r['qpc_ticks'])/1e4)
F=C.defaultdict(list)
for r in csv.DictReader(open(R+'frames.csv')): F[r['swap_chain']].append(int(r['qpc_ticks'])/1e4)
ev=[(json.loads(l)['qpc_ticks']/1e4,json.loads(l)['name']) for l in open(R+'scenario.jsonl') if l.strip()]
s0=min(t for t,n in ev if n=='flight'); s1=max(t for t,n in ev)
for n,D in(('presents',P),('frames',F)):
    for k,v in D.items():
        v=[t for t in v if s0<=t<=s1]; g=[b-a for a,b in zip(v,v[1:])]
        if len(g)>50: q=sorted(g); print(n,k[-8:],len(v),'median %.1f  99%% %.1f  99.9%% %.1f  max %.0f | gaps >25ms %d >40 %d >60 %d'%(q[len(q)//2],q[int(.99*len(q))],q[int(.999*len(q))],q[-1],sum(x>25 for x in g),sum(x>40 for x in g),sum(x>60 for x in g)))
v=[t for t in max(P.values(),key=len) if s0<=t<=s1]; g=[b-a for a,b in zip(v,v[1:])]
last=-1e9; shown=0
for i,x in enumerate(g):
    if x>40 and v[i]-last>1500 and shown<14:
        last=v[i]; shown+=1; near=[n for t,n in ev if abs(t-v[i])<1500]
        print('at %.1f s %s:'%((v[i]-s0)/1000,near or ''),' '.join('%.0f'%y for y in g[max(0,i-6):i]),'[%.0f]'%x,' '.join('%.0f'%y for y in g[i+1:i+31]))
