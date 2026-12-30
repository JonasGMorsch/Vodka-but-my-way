# How evenly the shown pictures (generated ones too) come, for the last N runs or the runs named. even_pictures.py [-n N] [run ...]
import sys,os,json,statistics as st
B=r'@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\work\runs'
a=sys.argv[1:]; n=int(a[a.index('-n')+1]) if '-n' in a else 0
R=sorted(os.listdir(B))[-n:] if n else a
q=lambda v,p:v[min(len(v)-1,int(len(v)*p))]
print('run | priority | pictures/s | gap: middle, 1% over, 0.1% over, longest | pairs more than 4 ms / 8 ms unlike')
for r in R:
    d=f'{B}\\{r}\\'; ev=[json.loads(x) for x in open(d+'scenario.jsonl',encoding='utf-8') if x.strip()]
    fl=[e for e in ev if e.get('name')=='flyover']
    P=[l.split(',') for l in open(d+'presents.csv').read().split('\n')[1:] if l]
    t=[int(x[0])/1e4 for x in P]
    ks=[k for k in (fl[0] if fl else {}) if 'qpc' in k and 'hz' not in k]
    if ks and len(fl)>1: lo,hi=fl[0][ks[0]]/1e4,fl[-1][ks[0]]/1e4; t=[x for x in t if lo<=x<=hi]
    g=[y-x for x,y in zip(t,t[1:])]; s=sorted(g); u=[abs(x-y) for x,y in zip(g,g[1:])]
    log=open(d+'run.json',encoding='utf-8',errors='replace').read(); pr='normal' if 'XEFG_QUEUE_PRIORITY' in log else 'high?'
    print(f"{r[-8:]} | {pr} | {1000*len(g)/sum(g):.1f} | {st.median(g):.1f}, {q(s,.99):.1f}, {q(s,.999):.1f}, {s[-1]:.1f} | {100*sum(x>4 for x in u)/len(u):.1f}% / {100*sum(x>8 for x in u)/len(u):.1f}%")
