"""Which entries a compute program names by number and may WRITE, from the program itself. usage: slots_written.py <list> -> slots-written.txt (hash: w<entry>.. r<entry>.. ?=not traced)"""
import re,sys,os,subprocess as S
from concurrent.futures import ThreadPoolExecutor
DXC='C:/VulkanSDK/1.4.363.0/Bin/dxc.exe'; D='@WORK@/victory-cache/shaders-v7/'
want={}
for l in (l for f in sys.argv[1:] for l in open(f,encoding='utf8',errors='replace')):
    m=re.search(r' cs=([0-9a-f]{16})',l)
    if m:
        e=set(re.findall(r' n(\d+\.\d+)=',l))
        if e: want.setdefault(m[1],set()).update(e)
def one(h):
    f=D+h+'.compute.dxil'
    if not os.path.exists(f): return h,None
    t=S.run([DXC,'-dumpbin',f],capture_output=True,text=True,errors='replace').stdout; d={}
    for m in re.finditer(r'^\s*(%[\w.]+) = (.*)$',t,re.M): d[m[1]]=m[2]
    def const(v,deep=0):
        """the constant part of an address"""
        if not v.startswith('%'): return int(v) if re.fullmatch(r'-?\d+',v) else 0
        x=d.get(v,''); m=re.match(r'(add|or)(?: \w+)* i32 (\S+), (\S+)',x)
        if m and deep<8: return const(m[2],deep+1)+const(m[3],deep+1)
        return 0
    def loads(v,deep=0,seen=None):
        seen=seen if seen is not None else set()
        if v in seen or deep>14 or not v.startswith('%'): return set()
        seen.add(v); x=d.get(v,'')
        m=re.search(r'@dx\.op\.rawBufferLoad\.i32\(i32 139, %dx\.types\.Handle (%\w+), i32 (\S+), i32',x)
        if m: return {const(m[2])}
        if '@dx.op.' in x and 'cbufferLoad' not in x and 'dx.op.binary' not in x:
            return set()
        if x.startswith('extractvalue'):
            m=re.match(r'extractvalue \S+ (%\w+), (\d+)',x); s=loads(m[1],deep+1,seen) if m else set(); return {c+4*int(m[2]) for c in s} if m else s
        out=set()
        for y in re.findall(r'%[\w.]+',x.split('  ;')[0]):
            if y in d: out|=loads(y,deep+1,seen)
        return out
    w=set();r=set();bad=0
    for v,x in d.items():
        m=re.search(r'annotateHandle\(i32 216, %dx\.types\.Handle (%\w+), %dx\.types\.ResourceProperties \{ i32 (-?\d+),',x)
        if not m: continue
        c=re.search(r'createHandleFromHeap\(i32 218, i32 (\S+), i1 false',d.get(m[1],''))
        if not c: continue
        uav=bool(int(m[2])&0x1000); L=loads(c[1])
        if not L: bad+=1
        for o in L: (w if uav else r).add(o//4)
    return h,(want[h],w,r,bad,len(d))
if __name__=='__main__':
    with ThreadPoolExecutor(2) as p: R=list(p.map(one,want))
    o=open('slots-written.txt','w'); miss=amb=ok=0
    for h,v in R:
        if v is None: miss+=1; o.write(h+' MISSING\n'); continue
        e,w,r,bad,_=v; o.write('%s entries %s | w %s | r %s | untraced %d\n'%(h,' '.join(sorted(e)),sorted(w),sorted(r),bad)); ok+=1; amb+=bad>0
    print('programs',len(R),'read',ok,'missing',miss,'with untraced',amb)
