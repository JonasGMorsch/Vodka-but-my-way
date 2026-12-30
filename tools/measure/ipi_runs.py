"""Core interrupts (KiIpiProcessRequests) of each profiled drive: ms a frame, by second, and what other processes ran (12/24).
usage: py -3.11 -I ipi_runs.py <label:fps> ..."""
import sys,collections as C
from concurrent.futures import ProcessPoolExecutor
X='@WORK@/victory-cache/xperf/%s-prof.txt'; IPI=((0x3b7160,0x3b7700),(0x6c1c00,0x6c1c46))
def one(a):
    l,fps=a.rsplit(':',1); base=None; S=C.Counter(); O=C.Counter(); P=C.Counter(); H=C.Counter(); t0=t1=0; cpu=C.Counter()
    for t in open(X%l,errors='replace'):
        h=t[:40]
        if base is None and 'I-DCStart' in h and 'system32\\ntoskrnl' in t: base=int(t.split(',')[3],16)
        if 'SampledProfile' not in h or 'Idle' in t[:70]: continue
        q=t.split(',')
        if not q[1].strip().isdigit(): continue
        t1=int(q[1]); t0=t0 or t1; p=q[2].split('(')[0].strip(); P[p]+=1
        if base and 'ntoskrnl' in t:
            r=int(q[4],16)-base
            if any(x<=r<y for x,y in IPI): S[(t1-t0)//1000000]+=1; O[p]+=1
    s=(t1-t0)/1e6; w=.25/(s*float(fps)); n=int(s)
    return l,O['larp-134-v6.exe']*w,[round(S[i]*.25/float(fps),1) for i in range(n+1)],{k:round(v*w,2) for k,v in P.most_common(9)}
if __name__=='__main__':
    with ProcessPoolExecutor(6) as p:
        for l,m,b,o in p.map(one,sys.argv[1:]): print('%-11s %5.2f  %s\n      %s'%(l,m,b,o))
