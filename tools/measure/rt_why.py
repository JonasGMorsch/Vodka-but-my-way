"""Why a quick ray-tracing build was made although a prebuilt one comes too (12/26). usage: rt_why.py <victory.log of lbm> [last s=40]"""
import re,sys,collections as C
keep=float(sys.argv[2]) if len(sys.argv)>2 else 40
sec=lambda l:(lambda t:int(t[1])*3600+int(t[2])*60+float(t[3]))(re.search(r'T(\d+):(\d+):([\d.]+)Z',l))
F={}; ids=C.defaultdict(list); Q=[]; U=C.defaultdict(list); un=[]; end=0
for l in open(sys.argv[1],encoding='utf-8',errors='replace'):
    if 'rt find: id' in l:
        m=re.search(r'id=(\w+) word=(\w+) dest=(\w+) second=(\w+) drawable=(\w+) unpacked=(\w+) prebuilt: (.*)',l); s=sec(l); e=(s,m[1],int(m[2],16),int(m[3],16),m[5],m[6]=='true',m[7].strip())
        ids[m[1]].append(e)
        if not e[5]: F[e[3]]=e
    elif 'rt build: bottom' in l:
        m=re.search(r'flags=0x([0-9a-f]+) descs=(\d+) dest=0x([0-9a-f]+)\+0x([0-9a-f]+)',l); s=sec(l); end=s; f=int(m[1],16)
        sh=tuple(re.findall(r'vertices=(\d+) vfmt=\d+ ib=0x[0-9a-f]+ indices=(\d+)',l)); d=int(m[3],16)
        if f==0xa: Q.append((s,sh,d))
        elif f==0x14: U[sh].append((s,d))
def why(t):
    if t.startswith('none'): return 'no prebuilt set given'
    st=int(re.search(r'state=(\w+)',t)[1],16); mem=re.search(r'memory=(\w+)',t)[1]; h=re.search(r'has=(\w+) of=(\d+)',t); lv=re.search(r'level=(\d+)',t)[1]
    if st&6!=2: return 'set there, state %x (not loaded)'%st
    if not h: return 'index past its count'
    if h[1]=='0': return 'set loaded, nothing in it'
    if mem=='0': return 'set loaded, memory not there'
    return 'set loaded, made for level %s, asked for %s'%(h[2],lv) if h[2]!=lv else 'usable'
G=C.defaultdict(lambda:[0,0,0,C.Counter()]); n=0
for s,sh,d in Q:
    if s<end-keep: continue
    n+=1; e=F.get(d); tw=[u for u in U.get(sh,()) if abs(u[0]-s)<1.5]; k=(bool(tw),why(e[6]) if e else 'not from this function'); g=G[k]; g[0]+=1; g[1]+=sum(int(i) for _,i in sh)//3
    if e:
        later=[x for x in ids[e[1]] if x[5] and x[0]>=e[0]-2]; g[2]+=bool(later)
print(n,'quick builds'); print('twin   builds triangles  same record unpacked later   what the check saw')
for (t,w),g in sorted(G.items(),key=lambda x:-x[1][1]): print('%-5s %7d %9d %7d   %s'%(t,g[0],g[1],g[2],w))
