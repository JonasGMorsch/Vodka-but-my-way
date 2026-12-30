"""Inclusive CPU ms per game frame of every function of ours on our own threads, by thread kind. (12/23)
usage: xperf ... -a dumper | py -3.11 -I incl_ours.py <proc.exe> <fps> [rows]"""
import sys,collections,re
proc=sys.argv[1]; fps=float(sys.argv[2]); rows=int(sys.argv[3]) if len(sys.argv)>3 else 70
I=collections.Counter(); X=collections.Counter(); seen={}; t0=t1=None; n=0
sh=lambda x: re.sub(r'(larp_gpu|larp_hle|vodka)::','',x.strip().split('!',1)[-1]).split('<')[0][-60:]
for l in sys.stdin:
    s=l.lstrip()
    if s.startswith('SampledProfile,'):
        p=[x.strip() for x in s.split(',',7)]
        if len(p)>6 and proc in p[2]:
            seen[(p[1],p[3])]=p[6]; t=int(p[1]); t0=t0 or t; t1=t
        if len(seen)>20000: seen=dict(list(seen.items())[-5000:])
    elif s.startswith('Stack,'):
        p=s.split(',',3); root=seen.pop((p[1].strip(),p[2].strip()),None)
        if root is None or 'title_start' in root: continue
        f=[x.strip() for x in p[3].split(', ')]; n+=1
        g=[sh(x) if x.startswith(proc) else x.split('!')[0] for x in f if x]
        for k in set(g): I[k]+=1
        X[g[0]]+=1
fr=(t1-t0)/1e6*fps
print('%.0f frames %.1f ms/frame'%(fr,n/fr))
for k,c in I.most_common(rows): print('%7.2f incl %6.2f self  %s'%(c/fr,X[k]/fr,k))
