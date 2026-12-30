"""While the title's job workers starve (at most K run): what every other thread of the game is at - running, or asleep where (12/25).
usage: starved_waits.py <title image> <pack> [K=3] [threads=26]"""
import sys
TH=int(sys.argv[4]) if len(sys.argv)>4 else 26
src=open(__file__.replace('starved_waits.py','starved.py'),encoding='utf-8').read(); a=src.index("who=Co.Counter()"); exec(src[:a].replace("replace('starved.py'","replace('starved_waits.py'"))
import itertools
E=[e for _,e in low]; cum=[0]+list(itertools.accumulate(e-s for s,e in low))
def ov(a,b):
    "microseconds of [a,b) that are low"
    def upto(t):
        i=bisect.bisect_right(L,t)-1
        return 0 if i<0 else cum[i]+min(t,E[i])-L[i]
    return upto(b)-upto(a)
out={}; W=Co.defaultdict(Co.Counter); R=Co.Counter(); NW=Co.Counter()
def short(v):
    f=[nm[x] for x in v]; f=[x for x in f if not re.match(r'(ntoskrnl|ntdll|KernelBase|kernel32|win32u|std::|core::|alloc::|parking|\?)',x)]
    return ' < '.join(f[:6])
for c in D['cs']:
    t,new,old=c[0],c[1],c[2]
    if new in out:
        t1_,s=out.pop(new); o=ov(t1_,t)
        if o>0: W[new][(short(st[(t,new)]) if (t,new) in st else '?')+s]+=o
    if old: out[old]=(t,' [ready]' if c[4] in('Running','Ready','Standby') else '')
for tid,x in iv.items(): R[tid]=sum(ov(s,e) for s,e in x)
key=Co.Counter({t:R[t] for t in R if t and t not in wk and (N.get(t) or '')})
names=[t for t,_ in key.most_common(TH)]
mains=[t for t in N if N[t] in('title-main','main')]
for t in dict.fromkeys(mains+names):
    if str(N.get(t)).startswith('larp-list') and t!=next(x for x in names if str(N.get(x)).startswith('larp-list')): continue
    print('%s %s: runs %.0f%% of the starved time (%.0f%% of all)'%(t,N.get(t),100*R[t]/T,100*sum(e-s for s,e in iv[t])/tot))
    for s,o in W[t].most_common(4):
        if o/T>.03: print('      %4.0f%% asleep: %s'%(100*o/T,s[:230]))
