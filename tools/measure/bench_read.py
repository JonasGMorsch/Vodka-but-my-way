"""12/29: reads the bench of forms: each form's time against the pack's own in the turns next to it (the camera stands still, the world goes on).
usage: bench_read.py <bench dir> <least gain ms> <run folder>..."""
import sys,re,json,statistics as S,collections as C
I=json.load(open(sys.argv[1]+'/index.json')); least=float(sys.argv[2]); G=C.defaultdict(list); base=C.defaultdict(list); act=C.defaultdict(list)
for run in sys.argv[3:]:
    T=[]; last=None; was=0; paused=busy=0
    for l in open(run+'/victory.log',encoding='utf8',errors='replace'):
        if "card's time per frame over" in l: work=float(re.search(r'worked ([\d.]+) ms',l)[1]); last={h:float(ms) for ms,h in re.findall(r'\| ([\d.]+) ms \([\d.]+x\) cs=([0-9a-f]{16})',l)}; act['all'].append(float(re.search(r'worked ([\d.]+) ms',l)[1]))
        m=re.search(r'times above are of turn (\d+) of (\d+)',l)
        if m and last is not None:
            made=int(re.search(r'; (\d+) forms made',l)[1])
            # (Not in the pause menu, where nothing of the world is drawn, and not while many forms are being compiled beside it.)
            if work>=15 and made-was<=8: T.append((int(m[1]),last))
            elif work<15: paused+=1
            else: busy+=1
            last=None; was=made
    print(run[-30:],len(T),'turns used, left out',paused,'paused and',busy,'while compiling'); T=T[4:]                                                       # (loading, and forms not made yet)
    for i,(t,v) in enumerate(T):
        for h,ms in v.items():
            k=f'{h}.{t}'
            if k not in I: base[h].append(ms); continue
            near=[T[j][1][h] for j in range(max(0,i-4),min(len(T),i+5)) if f'{h}.{T[j][0]}' not in I and h in T[j][1]]
            if near and S.mean(near)>0: G[k].append(ms/S.mean(near)-1)
rows=[]
for k,g in G.items():
    h=k.split('.')[0]; n=len(g); m=S.median(g); e=(S.stdev(g)/n**.5 if n>2 else 9); rows.append((S.mean(base[h]),h,m,e,n,I[k],k))
best={}
for r in rows:
    if r[4]>=3 and r[2]+2*r[3]<0 and (r[1] not in best or r[2]<best[r[1]][2]): best[r[1]]=r
W=sorted(best.values(),key=lambda r:r[0]*r[2]); print('%d reports of %.2f ms; %d forms of %d programs timed; %d programs have a form that is surely faster'%(len(act['all']),S.mean(act['all'] or [0]),len(rows),len({r[1] for r in rows}),len(W)))
print('all of the best together: %.3f ms a frame (each picked as the best of many: expect less)'%sum(r[0]*r[2] for r in W))
for b,h,m,e,n,t,k in W:
    if -b*m>=least: print('%s %.3f ms %+5.1f%% +-%.1f (%d) = %+.3f ms  %s  turn %s'%(h,b,100*m,100*e,n,b*m,' '.join(t[:3]),k.split('.')[1]))
sys.stdout.flush(); json.dump({r[1]:dict(file=r[6],gain=r[2],err=r[3],ms=r[0],tags=r[5]) for r in W},open(sys.argv[1]+'/best.json','w'))
T=C.defaultdict(list)
for b,h,m,e,n,t,k in rows:
    for x in t: T[x].append((b,m))
print('a whole setting for all programs:'); [print('  %-28s %+.3f ms over %d programs'%(x,sum(b*m for b,m in v),len(v))) for x,v in sorted(T.items(),key=lambda q:sum(b*m for b,m in q[1]))[:12]]
