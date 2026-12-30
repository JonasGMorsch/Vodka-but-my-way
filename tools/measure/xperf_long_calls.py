"""Functions that hold a `larp-list` thread for several samples in a row although they are rare overall (12/23).
usage: py -3.11 -I xperf_long_calls.py <dump> <thr.txt> [min run in samples=4] [thread prefix=larp-list]"""
import sys,collections
dump,thr=sys.argv[1:3]; m=int(sys.argv[3]) if len(sys.argv)>3 else 4; pre=sys.argv[4] if len(sys.argv)>4 else 'larp-list'
W=set()
for l in open(thr,encoding='utf-8',errors='replace'):
    p=[x.strip() for x in l.split(',')]
    if p[-1].strip('"').startswith(pre): W.add(p[3])
sm=collections.defaultdict(list); cur=None
with open(dump,encoding='utf-8',errors='replace') as fh:
    for l in fh:
        if 'Stack,' in l[:30]:
            if cur is not None:
                p=l.split(',',5)
                if len(p)==6: cur[1].append(p[5].strip())
        elif 'SampledProfile,' in l[:30]:
            p=l.split(',',5); tid=p[3].strip(); cur=None
            if tid in W and p[1].strip().isdigit(): cur=(int(p[1]),[]); sm[tid].append(cur)
        else: cur=None
n=sum(map(len,sm.values())); inc=collections.Counter()
for v in sm.values():
    for _,s in v: inc.update(set(s))
runs=collections.defaultdict(list); under=collections.defaultdict(collections.Counter)
for tid,v in sm.items():
    live={}
    for i,(t,s) in enumerate(v+[(10**12,[])]):
        S=set(s) if i and i<len(v) and t-v[i-1][0]<3000 else (set(s) if i<len(v) else set())
        if i and i<len(v) and t-v[i-1][0]>=3000: S0=set()
        else: S0=S
        for f in [f for f in live if f not in S0]:
            a=live.pop(f)
            if i-a>=m: runs[f].append((i-a,v[a][0])); [under[f].update([x[1][0]]) for x in v[a:i] if x[1]]
        for f in s: live.setdefault(f,i)
print('%d samples, %d threads'%(n,len(sm)))
o=sorted((f for f in runs if inc[f]<.12*n),key=lambda f:-sum(r for r,_ in runs[f]))
for f in o[:40]:
    r=runs[f]; tot=sum(x for x,_ in r)
    print('%5d ms in %3d runs (longest %3d), %4.1f%% of its own time, incl %4.1f%%  %s\n        leaf: %s'%(tot,len(r),max(x for x,_ in r),100*tot/inc[f],100*inc[f]/n,f[:130],'; '.join('%s %d'%(k[-60:],c) for k,c in under[f].most_common(3))))
