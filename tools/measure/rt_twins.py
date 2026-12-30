"""Meshes whose ray-tracing structure is built twice, by the caller that queued the quick one (12/26). usage: rt_twins.py <victory.log of lbm> [last s=40]"""
import re,sys,collections as C
keep=float(sys.argv[2]) if len(sys.argv)>2 else 40
sec=lambda l:(lambda t:int(t[1])*3600+int(t[2])*60+float(t[3]))(re.search(r'T(\d+):(\d+):([\d.]+)Z',l))
rec={}; Q=[]; U=C.defaultdict(list); fin={}; copies=[]; end=0
for l in open(sys.argv[1],encoding='utf-8',errors='replace'):
    if 'rt rec: id' in l:
        m=re.search(r'id=(\w+) word=(\w+)>(\w+) dest=(\w+)>(\w+) second=(\w+)>(\w+) size=(\w+) mark=(\w+) flags=(\w+) mode=(\w+) geometry=(\w+) by (.*)',l)
        if m and m[4]=='0' and m[5]!='0': rec[int(m[5],16)]=(sec(l),m)
    elif 'rt build: bottom' in l:
        m=re.search(r'flags=0x([0-9a-f]+) descs=(\d+) dest=0x([0-9a-f]+)\+0x([0-9a-f]+)',l); s=sec(l); end=s
        sh=tuple(re.findall(r'vertices=(\d+) vfmt=\d+ ib=0x[0-9a-f]+ indices=(\d+)',l)); f=int(m[1],16)&~32; d=int(m[3],16)
        if f in(0xa,0xb,0x6,0x7) and not int(m[1],16)&32: Q.append((s,f,sh,rec.get(d),int(m[4],16),d))
        elif f==0x14: U[sh].append(s)
    elif 'rt call: copy' in l: m=re.search(r'([0-9a-f]+)>([0-9a-f]+) mode',l); copies.append((int(m[1],16),int(m[2],16)))
src={a for a,b in copies}; G=C.defaultdict(lambda:[0,0,0,0,C.Counter(),C.Counter(),0])
for s,f,sh,r,z,d in Q:
    if s<end-keep: continue
    m=r and r[1]; by=' '.join(m[13].split()[:4]) if m else '?'
    g=G[f,by]; tri=sum(int(i) for _,i in sh)//3; tw=any(abs(u-s)<1.5 for u in U.get(sh,())); g[0]+=1; g[1]+=tri; g[2]+=tw; g[3]+=tri*tw; g[6]+=d in src
    if m: g[4][int(m[2],16)&15]+=1; g[5]['%s/%s'%(m[10],m[11])]+=1
print('flags  builds  triangles  twins  their triangles  compacted  kind  flags/mode  queued by')
for (f,by),g in sorted(G.items(),key=lambda x:-x[1][1]): print('%4x %7d %9d %6d %9d %8d   %s  %s  %s'%(f,g[0],g[1],g[2],g[3],g[6],dict(g[4].most_common(4)),dict(g[5].most_common(2)),by))
