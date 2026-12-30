"""Inclusive CPU ms per game frame of each of our hooks on the game's threads (the outermost of our frames that the game
called), with the chains below it, and who calls chosen leaf functions. (12/23)
usage: xperf -i x.etl -symbols -a dumper -range A B | py -3.11 -I hook_cost.py <proc.exe> <fps> <leaf,leaf,...>"""
import sys,collections,re
proc=sys.argv[1]; fps=float(sys.argv[2]); want=[w for w in (sys.argv[3] if len(sys.argv)>3 else '').split(',') if w]
H=collections.Counter(); sub=collections.defaultdict(collections.Counter); L=collections.defaultdict(collections.Counter); seen={}; t0=t1=None
def short(x):
    x=x.strip().split('!',1)[-1]; return re.sub(r'(larp_gpu|larp_hle|vodka)::','',x).split('<')[0][-44:]
for l in sys.stdin:
    s=l.lstrip()
    if s.startswith('SampledProfile,'):
        p=[x.strip() for x in s.split(',',7)]
        if len(p)>6 and proc in p[2]:
            seen[(p[1],p[3])]=p[6]
            t=int(p[1]); t0=t0 or t; t1=t
        if len(seen)>20000: seen=dict(list(seen.items())[-5000:])
    elif s.startswith('Stack,'):
        p=s.split(',',3); root=seen.pop((p[1].strip(),p[2].strip()),None)
        if root is None: continue
        f=[x.strip() for x in p[3].split(', ')]
        if f and f[0].startswith('ntoskrnl'): 
            while f and f[0].startswith('ntoskrnl'): f.pop(0)
            f=['kernel!kernel']+f
        for w in want:
            if f and w in f[0]: L[w][' < '.join(short(x) for x in f[1:6])]+=1
        if 'title_start' not in root: continue
        out=None
        for i,x in enumerate(f):
            if x.startswith('larp-image'): out=i; break
        if not out: continue
        mine=[i for i in range(out) if f[i].startswith(proc)]
        if not mine: H['(no frame of ours) '+f[out-1].split('!')[0]+'!'+short(f[out-1])]+=1; continue
        h=short(f[mine[-1]]); H[h]+=1; sub[h][' < '.join(short(x) for x in f[:mine[-1]][:4])]+=1
fr=(t1-t0)/1e6*fps
print('%.0f frames; hooks total %.1f ms/frame'%(fr,sum(H.values())/fr))
for h,c in H.most_common(26):
    print('%6.2f  %s'%(c/fr,h))
    for k,d in sub[h].most_common(4):
        if d/fr>=0.12: print('          %5.2f %s'%(d/fr,k[:200]))
for w in want:
    n=sum(L[w].values()); print('## %s %.2f'%(w,n/fr))
    for k,c in L[w].most_common(10): print('   %5.2f %s'%(c/fr,k[:230]))
