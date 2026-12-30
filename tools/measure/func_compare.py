"""CPU ms per real frame by function (title and ours), run groups side by side, from prof_at_flight.ps1 captures. (12/23)
usage: py -3.11 -I func_compare.py <image.dll> <rows> <fps1:dump1.txt,...> <fps2:dump2.txt,...>   (dumps: xperf -i etl -o txt -a dumper)
Functions by RVA from the exception tables of the title's image and, with env EXE=<the exe that ran>, of ours."""
import sys,struct,bisect,collections,re
import os
class Image:
    def __init__(self,path):
        d=self.d=open(path,'rb').read(); pe=struct.unpack_from('<I',d,60)[0]; ns=struct.unpack_from('<H',d,pe+6)[0]; oh=struct.unpack_from('<H',d,pe+20)[0]
        self.sec=[struct.unpack_from('<IIII',d,pe+24+oh+40*i+8) for i in range(ns)]
        xr,xs=struct.unpack_from('<II',d,pe+24+112+24); o=self.off(xr); self.F=sorted(struct.unpack_from('<III',d,o+12*i) for i in range(xs//12)); self.S=[f[0] for f in self.F]
        self.size=struct.unpack_from('<I',d,pe+24+56)[0]; self.cache={}
    def off(self,r): return next(ro+r-va for vs,va,rs,ro in self.sec if va<=r<va+max(vs,rs))
    def root(self,f):
        for _ in range(8):
            u=self.off(f[2])
            if not self.d[u]>>3 & 4: return f
            f=struct.unpack_from('<III',self.d,u+4+2*((self.d[u+2]+1)&~1))
        return f
    def name(self,r):
        i=bisect.bisect_right(self.S,r)-1; f=self.F[i]
        if i>=0 and r<f[1]:
            if f not in self.cache: self.cache[f]='%x'%self.root(f)[0]
            return self.cache[f]
        return 'leaf %x'%(r&~0x3f)
rows=int(sys.argv[2]); T_=Image(sys.argv[1]); O_=Image(os.environ['EXE']) if 'EXE' in os.environ else None
def read(p,fps):
    C=collections.Counter(); base=ours=None; t0=t1=None; raw=collections.Counter()
    for l in open(p,encoding='utf-8',errors='replace'):
        k=l[:40]
        if 'SampledProfile' in k:
            q=l.split(',',8)
            if not q[1].strip().isdigit(): continue
            t=int(q[1]); t0=t0 or t; t1=t
            if 'larp-134-v6.exe (' not in q[2]: continue
            m=q[7].strip().split('!')[0].strip('"') if len(q)>7 else '?'
            raw[(int(q[4],16),m)]+=int(q[8].split(',')[-1]) if False else 1
        elif ours is None and ('ImageId' in k or 'I-DC' in k) and 'larp-134-v6.exe"' in l: ours=int(re.search(r'\),\s*(0x[0-9a-f]+)',l)[1],16)
        elif base is None and ('ImageId' in k or 'I-DC' in k) and 'larp-image-b99f' in l and '.dll' in l:
            m=re.search(r'\),\s*(0x[0-9a-f]+)',l); base=int(m[1],16) if m else None
    fr=(t1-t0)/1e6*fps
    for (a,m),c in raw.items():
        C['title '+T_.name(a-base) if base and 0<=a-base<T_.size else '* ours '+O_.name(a-ours) if O_ and ours and 0<=a-ours<O_.size else '* '+m+(' %x'%(a>>6<<6) if 'Unknown' in m else '')]+=c
    return {k:v/fr for k,v in C.items()},base
def step(p):   # ms per sample: 0.25
    return .25
def group(s):
    G=collections.Counter(); L=s.split(',')
    for x,(r,b) in zip(L,POOL.map(read,[x.split(':',1)[1] for x in L],[float(x.split(':',1)[0]) for x in L])):
        p=x.split(':',1)[1]
        for k,v in r.items(): G[k]+=v*step(p)/len(L)
        print('%s: %.1f ms/frame, title at %s'%(p,sum(r.values())*.25,hex(b) if b else None))
    return G
if __name__=='__main__':
    from concurrent.futures import ProcessPoolExecutor
    POOL=ProcessPoolExecutor(8)
    A,B=group(sys.argv[3]),group(sys.argv[4]); T=lambda G,k: sum(v for n,v in G.items() if n.startswith(k))
    print('title %.2f -> %.2f   all else %.2f -> %.2f'%(T(A,'title'),T(B,'title'),T(A,'*'),T(B,'*')))
    for k in sorted((k for k in set(A)|set(B)),key=lambda k:-abs(A[k]-B[k]))[:rows]: print('%8.2f -> %6.2f  %+6.2f  %s'%(A[k],B[k],B[k]-A[k],k))
