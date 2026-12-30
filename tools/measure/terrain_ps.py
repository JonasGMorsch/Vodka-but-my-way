"""12/27: pixel programs that are drawn with the ground's mesh programs (names with 'Terrain'), from the list of created pipelines. usage: terrain_ps.py <*.pipelines> [out.txt]"""
import struct,sys,collections as C
N={}
for l in open('@WORK@/victory-cache/shader-names.txt'):
    a=l.split()
    if len(a)>=3: N[int(a[0],16)]=a[2]
b=open(sys.argv[1],'rb').read(); assert b[:8]==b'VICPSOS1'; at=8; P=C.Counter()
while at+4<=len(b):
    n,=struct.unpack_from('<I',b,at); r=b[at+4:at+4+n]; at+=4+n; k=r[0]; pr={r[1+9*i]:struct.unpack_from('<Q',r,2+9*i)[0] for i in range(k)}
    if any('Terrain' in N.get(h,'') and 'Shadow' not in N.get(h,'') for h in pr.values()): P[pr.get(1,0)]+=1
S=C.defaultdict(list)
for h,c in P.items(): S[N.get(h,'?').rsplit('_',1)[0]].append((h,c))
for k,v in sorted(S.items(),key=lambda x:-len(x[1])): print('%-60s %4d programs, %5d pipelines, e.g. %016x'%(k,len(v),sum(c for _,c in v),v[0][0]))
if len(sys.argv)>2: open(sys.argv[2],'w').write('\n'.join('%016x'%h for h in P if h))
