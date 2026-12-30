"""12/27: what ended the runs of joined draws, for each value of a live switch: per 1,000 draws, from the counters in a log. usage: run_ends.py <victory.txt> <switch> """
import re,sys,collections as C
prev=None; val='?'; T=C.defaultdict(C.Counter); changed=False
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    m=re.search(re.escape(sys.argv[2])+r'=(\d+)',l)
    if m and 'mesh draws in' not in l and m[1]!=val: val=m[1]; changed=True
    m=re.search(r'(\d+) mesh draws in (\d+) calls, added up in (\d+) stretches.*?; (\d+) held back, let go (\d+) times\); runs ended by: (.*)',l)
    if not m: continue
    now=C.Counter({'draws':int(m[1]),'calls':int(m[2]),'stretches':int(m[3]),'held':int(m[4]),'let go':int(m[5])})
    for x in m[6].strip().split(', '): k,v=x.rsplit(' ',1); now[k]=int(v)
    if prev is not None and not changed:
        for k in now: T[val][k]+=now[k]-prev[k]
    prev=now; changed=False
K=[k for k in next(iter(T.values()))] if T else []
print('%-62s'%'per 1,000 draws',*('%9s'%v for v in T)); 
for k in sorted({k for t in T.values() for k in t}): print('%-62s'%k,*('%9.1f'%(1000*t[k]/max(1,t['draws'])) for t in T.values()))
