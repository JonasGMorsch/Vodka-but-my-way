"""Which compute of a frame could run beside its geometry: by what each command reads and writes. usage: movable.py <list> <victory.log>"""
import re,sys,collections as C,bisect
from collide import load,N
F=load(sys.argv[1]); log=[l for l in open(sys.argv[2],encoding='utf8',errors='replace') if "card's time per frame over" in l][-14:]
T=C.Counter();X=C.Counter()
for l in log:
    for ms,x,k in re.findall(r'\| ([\d.]+) ms \(([\d.]+)x\) ([^|]*)',l.split('compute queue')[0]):
        m=re.match(r'cs=([0-9a-f]{16})',k.strip())
        if m: n=re.sub(r'_[0-9a-f]{8}$','',N.get(m[1],m[1])); T[n]+=float(ms)/len(log); X[n]+=float(x)/len(log)
cost=lambda n:T[n]/max(X[n],1)
# only where the buffer is one of the frame's own arguments: skipped (written by the processor)
cmds=[(i,n,r,w) for i,L in enumerate(F) for n,r,w in L]
# last writer and readers by texture, and by 64 KB granule of buffers
lastw={};lastr=C.defaultdict(lambda:-1); early=[0]*len(cmds); used=[None]*len(cmds)
def keys(s):
    for x in s:
        if isinstance(x,str): yield x
        elif x[1]-x[0]<=0x40000: 
            for g in range(x[0]>>8,(x[1]+255)>>8): yield g
        else:
            for g in range(x[0]>>16,(x[1]+65535)>>16): yield ('L',g)
geo=[i for i,L in enumerate(F) if sum(1 for n,_,_ in L if n.startswith('draw'))>150]; print('lists with geometry',geo)
for k,(i,n,r,w) in enumerate(cmds):
    e=-1; kr=list(keys(r)); kw=list(keys(w))
    for x in kr: e=max(e,lastw.get(x,-1))
    for x in kw: e=max(e,lastw.get(x,-1),lastr[x])
    early[k]=e
    for x in kr+kw:
        p=lastw.get(x)
        if p is not None and x in set(kr) and used[p] is None: used[p]=k
    for x in kr: lastr[x]=k
    for x in kw: lastw[x]=k
# chains: what a command needs, needs what it needs. Level by list of the last geometry command it hangs on
hang=[-1]*len(cmds)
for k,(i,n,r,w) in enumerate(cmds):
    e=early[k]; h=-1
    if e>=0: h=hang[e]
    hang[k]=max(h, i if n.startswith('draw') else -1)
tot=C.Counter(); by=C.defaultdict(lambda:[0,0,99,0,99])
for k,(i,n,r,w) in enumerate(cmds):
    if n.startswith('draw') or i<1: continue
    c=cost(n); le=cmds[early[k]][0] if early[k]>=0 else -1; room=i-le
    tot[room>=4]+=c
    if room>=4: b=by[n]; b[0]+=c;b[1]+=1;b[2]=min(b[2],le);b[3]=max(b[3],i);b[4]=min(b[4],cmds[used[k]][0] if used[k] else 99)
print('compute that could begin four lists or more before it does: %.2f ms, the rest %.2f'%(tot[True],tot[False]))
print('   ms  starts  could follow list / is in list / first used in list')
for n,b in sorted(by.items(),key=lambda x:-x[1][0])[:40]: print('%6.3f %4d   %3d / %3d / %3d   %s'%(b[0],b[1],b[2],b[3],b[4],n))
