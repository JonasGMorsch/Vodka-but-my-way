"""12/27: may the draws of a pass change places? The depth, stencil and blend rules of the pipelines that a listing's draws have, from the list of created pipelines. usage: pass_rules.py <list.txt> <*.pipelines>"""
import re,sys,struct,collections as C
FN=['','never','<','=','<=','>','!=','>=','always']; OP=['','keep','zero','replace','inc','dec','invert','inc-w','dec-w']
b=open(sys.argv[2],'rb').read(); assert b[:8]==b'VICPSOS1'; at=8; P=C.defaultdict(set); un=C.Counter()
while at+4<=len(b):
    n=struct.unpack_from('<I',b,at)[0]; r=b[at+4:at+4+n]; at+=4+n; k=r[0]; pr={r[1+9*i]:struct.unpack_from('<Q',r,2+9*i)[0] for i in range(k)}; o=1+9*k+1; d={}
    while o+8<=len(r):
        t,l=struct.unpack_from('<II',r,o); d[t]=r[o+8:o+8+l]; o+=8+l
    if 5 in pr: continue
    key='%016x'%pr.get(7,pr.get(0,0)),('%016x'%pr[1] if 1 in pr else '-')
    z=d.get(21) or d.get(10); 
    if z:
        e,w,f,s=struct.unpack_from('<4i',z,0); rm,wm=z[16],z[17]; ff=struct.unpack_from('<4i',z,20); bf=struct.unpack_from('<4i',z,36)
        depth=(f'test {FN[f]} {"writes" if w else "reads only"}' if e else 'no depth'); st='-' if not s else f'stencil {FN[ff[3]]} r{rm:02x} w{wm:02x} pass={OP[ff[2]]} zfail={OP[ff[1]]} fail={OP[ff[0]]}'+('' if ff==bf else ' two-sided')
    else: depth,st='default (< writes)','-'
    bl='-'
    if 8 in d:
        a2c,ind=struct.unpack_from('<2i',d[8],0); T=[struct.unpack_from('<9iB',d[8],8+40*i) for i in range(8)]; on=[i for i in range(8 if ind else 1) if T[i][0]]
        bl=('a2c ' if a2c else '')+(f'blends {on}' if on else '-'); mk=[T[i if ind else 0][9] for i in range(8)]
        bl+=' masks '+''.join('%x'%x for x in mk)
    P[key].add((depth,st,bl))
D=C.OrderedDict()
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    m=re.search(r' TO \[([^\]]*)\]',l); q=re.search(r'groups (\d+) triangles (\d+) clipped (\d+) pixels (\d+) TICKS (\d+)',l)
    if not(q and m) or ' mesh ' not in l: continue
    g=lambda k:(re.search(r'\b%s=(\w+)'%k,l) or [0,'-'])[1]; t=m[1].count(':Target'); c='6 targets' if t>=5 else '1-4 targets' if t else 'depth only'
    D.setdefault((c,(g('ms'),g('ps'))),[0,0]); D[c,(g('ms'),g('ps'))][0]+=1; D[c,(g('ms'),g('ps'))][1]+=int(q[5])/100
R=C.defaultdict(lambda:[0,0,0.]); 
for (c,k),(n,us) in D.items():
    v=P.get(k); s=' || '.join(' | '.join(x) for x in sorted(v)) if v else 'NOT FOUND'
    q=R[c,s]; q[0]+=1; q[1]+=n; q[2]+=us
for (c,s),q in sorted(R.items(),key=lambda x:(x[0][0],-x[1][1])): print(f'{c:12} {q[1]:5} draws {q[0]:3} pairs {q[2]/1e3:6.2f} ms alone: {s[:330]}')
