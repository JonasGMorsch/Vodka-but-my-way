"""12/29: the card's time at standing places, by setting. usage: stand_cmp.py <run>=<setting> ...   (runs with LARP_PC_RENDER_EVERY=60 LARP_PC_RENDER_TIMES_NAMED=900)
A place is told by its draws a frame; reports while the camera moves are left out by their scatter."""
import re,sys,statistics as S,collections as C
D=C.defaultdict(lambda:C.defaultdict(list)); K=C.defaultdict(lambda:C.defaultdict(list))
def kind(n): return 'compute' if n.startswith('cs=') else 'draws' if n.startswith('draws') else 'copies' if n.startswith('copies') else 'our own' if n.startswith('lists') else 'other'
for a in sys.argv[1:]:
    run,s=a.rsplit('=',1); T=[]; t0=None
    for l in open(run+'/victory.log',encoding='utf8',errors='replace'):
        if "card's time per frame over" not in l: continue
        h,m,x=l[11:26].split(':'); t=int(h)*3600+int(m)*60+float(x); w=float(re.search(r'worked ([\d.]+) ms',l)[1]); G=C.defaultdict(float)
        for ms,n in re.findall(r'\| ([\d.]+) ms \([\d.]+x\) ([^|]*)',l): G[kind(n.strip())]+=float(ms)
        T.append((t,w,G))
    T=[x for x in T if x[1]>15]; end=T[-1][0]
    # places by time from the end: the route is the same for all
    for x in T:
        b=end-x[0]
        for p,(lo,hi) in dict(second=(2,20),first=(28,44)).items():
            if lo<=b<=hi: D[p][(s,run)].append(x[1]); [K[p][(s,k)].append(v) for k,v in x[2].items()]
for p in D:
    print(p,'place'); 
    for (s,r),v in sorted(D[p].items()): print('  %-6s %s  %6.2f ms (n %d, spread %.2f)'%(s,r[-8:],S.median(v),len(v),S.pstdev(v)))
    ss=sorted({s for s,_ in K[p]}); ks=sorted({k for _,k in K[p]})
    for s in ss: print('  %-6s '%s+'  '.join('%s %.2f'%(k,S.median(K[p][(s,k)])) for k in ks if K[p][(s,k)]))
