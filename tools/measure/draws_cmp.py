"""12/29: drawing by kind of target, setting against setting, at the standing places of stand_cmp.py. usage: draws_cmp.py <run>=<setting> ..."""
import re,sys,statistics as S,collections as C
K=C.defaultdict(lambda:C.defaultdict(list))
for a in sys.argv[1:]:
    run,s=a.rsplit('=',1); T=[]
    for l in open(run+'/victory.log',encoding='utf8',errors='replace'):
        if "card's time per frame over" not in l: continue
        h,m,x=l[11:26].split(':'); t=int(h)*3600+int(m)*60+float(x); w=float(re.search(r'worked ([\d.]+) ms',l)[1]); G=C.defaultdict(float)
        for ms,n in re.findall(r'\| ([\d.]+) ms \([\d.]+x\) (draws [^|]*)',l):
            c=len(re.findall(':Target',n)); d='Depth' in n; G['shadows and depth alone' if c==0 else '%d targets%s'%(c,' and depth' if d else '')]+=float(ms)
        if w>15: T.append((t,G))
    e=T[-1][0]
    for t,G in T:
        for p,(lo,hi) in dict(second=(2,20),first=(28,44)).items():
            if lo<=e-t<=hi:
                for k,v in G.items(): K[p,k][s,run].append(v)
for (p,k),r in sorted(K.items(),key=lambda x:(x[0][0],-max(S.median(v) for v in x[1].values()))):
    m={s:[S.median(v) for (q,_),v in r.items() if q==s] for s in('old','mesh','all')}
    if max(map(max,filter(None,m.values())))>.1: print('%-7s %-28s '%(p,k)+'   '.join('%s %s'%(s,' '.join('%.3f'%x for x in v)) for s,v in m.items()))
