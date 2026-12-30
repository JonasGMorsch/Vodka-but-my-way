"""What a pixel program holds at its fullest, from RGA's listing. ps_who.py <..._pixel.isa> [least span]"""
import re,sys; sys.path.insert(0,'@WORK@/victory-cache/scripts'); import live_isa as L
I=[]; 
for l in open(sys.argv[1],errors='replace'):
    m=re.match(r'\s+(\S+)\s*(.*?)\s*// ([0-9A-F]{12}):\s*((?:[0-9A-F]{8} ?)+)',l)
    if m:
        op,a=m[1],m[2]
        if op.startswith(('s_branch','s_cbranch')): k=int(m[4].split()[0],16)&0xffff; a=str(k)
        I.append((int(m[3],16),op,a,l))
R,s,live=L.analyse(I); c=[bin(x).count('1') for x in live]; n=len(I)
print(n,'instructions, most alive',max(c),'| fullest by stretch of 200:',[max(c[a:a+200]) for a in range(0,n,200)])
p=c.index(max(c)); least=int(sys.argv[2]) if len(sys.argv)>2 else 100; f=lambda k:(I[k][1]+' '+I[k][2])[:62]; o=[]
for v in range(256):
    if live[p]>>v&1:
        x=next((k for k in range(p,n) if v in R[k][0]),None); w=next((k for k in range(p-1,-1,-1) if v in R[k][1]),None); o.append(((x or 99999)-p,v,w,x))
print('at',p,f(p))
for d,v,w,x in sorted(o,reverse=True):
    if d>=least: print(f'v{v} +{d} made {w} {f(w) if w is not None else "-"} | next {x} {f(x) if x else "-"}')
