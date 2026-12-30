"""CPU ms per game frame by the game's own functions (from the image's exception table). (12/23)
usage: py -3.11 -I title_funcs.py <samples.txt> <image.dll> <image base hex> <fps> [rows]"""
import sys,struct,bisect,collections
sp,img,base,fps=sys.argv[1],sys.argv[2],int(sys.argv[3],16),float(sys.argv[4]); rows=int(sys.argv[5]) if len(sys.argv)>5 else 45
d=open(img,'rb').read(); pe=struct.unpack_from('<I',d,60)[0]; ns=struct.unpack_from('<H',d,pe+6)[0]; os_=struct.unpack_from('<H',d,pe+20)[0]
opt=pe+24; pr,ps=struct.unpack_from('<II',d,opt+112+3*8); sec=[struct.unpack_from('<8sIIII',d,opt+os_+40*i) for i in range(ns)]
off=lambda r: next((r-s[2]+s[4] for s in sec if s[2]<=r<s[2]+max(s[1],s[3])),None)
o=off(pr); F=sorted(struct.unpack_from('<III',d,o+12*i) for i in range(ps//12)); F=[f for f in F if f[0]]
def root(f):   # chained unwind info belongs to the parent function
    for _ in range(8):
        u=off(f[2]); 
        if u is None or not d[u]>>3 & 4: return f
        f=struct.unpack_from('<III',d,u+4+2*((d[u+2]+1)&~1))
    return f
S=[f[0] for f in F]; C=collections.Counter(); T=collections.defaultdict(set); n=0; t0=t1=None; A=collections.defaultdict(collections.Counter)
size=0x0b06d000; cache={}
for l in open(sp,encoding='utf-8',errors='replace'):
    if 'SampledProfile' not in l[:40]: continue
    p=l.split(',',5)
    if not p[1].strip().isdigit(): continue
    t=int(p[1]); t0=t0 or t; t1=t; a=int(p[4],16)-base
    if not 0<=a<size: continue
    n+=1
    i=bisect.bisect_right(S,a)-1; f=F[i] if i>=0 and a<F[i][1] else None
    k=cache.setdefault(f,root(f)[0] if f else None) if f else 'leaf:%x'%(a&~0xff); C[k]+=1; T[k].add(p[3]); A[k][a]+=1
fr=(t1-t0)/1e6*fps; print('%d functions in table; title samples %.1f ms/frame'%(len(F),n/fr)); cum=0
for q in (10,25,50,100,250,500,1000,3000): print('top %d: %.0f%%'%(q,100*sum(c for _,c in C.most_common(q))/n),end='  ')
print()
for k,c in C.most_common(rows):
    top=' '.join('%x:%.2f'%(a,v/fr) for a,v in A[k].most_common(4)); print('%6.2f ms %4.1f%%  %-14s thr %2d  spots %4d  %s'%(c/fr,100*c/n,'%x'%k if isinstance(k,int) else k,len(T[k]),len(A[k]),top))
