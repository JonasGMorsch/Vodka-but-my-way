"""The frame as a chain of what needs what, in the order the lists RAN. For each longer piece of compute: how early it could begin, when it is first needed, and
how many ms of draws lie between (those it could run beside). usage: chain2.py <list> <victory.log>"""
import re,sys,collections as C
import collide
from collide import N
raw=open(sys.argv[1],encoding='utf8',errors='replace').read(); order=[x.lstrip('c') for x in raw.split('\n',1)[0].split()[1:]]
F=collide.load(sys.argv[1]); ids=[];
for m in re.finditer(r'^(\d+)\.\d+ ',raw,re.M):
    if m[1] not in ids: ids.append(m[1])
at={i:F[k] for k,i in enumerate(ids)}; F=[at.get(x,[]) for x in order]
log=[l for l in open(sys.argv[2],encoding='utf8',errors='replace') if "card's time per frame over" in l][-14:]
T=C.Counter();X=C.Counter();D=C.Counter();DX=C.Counter()
for l in log:
    for ms,x,k in re.findall(r'\| ([\d.]+) ms \(([\d.]+)x\) ([^|]*)',l.split('compute queue')[0]):
        m=re.match(r'cs=([0-9a-f]{16})',k.strip())
        if m: n=re.sub(r'_[0-9a-f]{8}$','',N.get(m[1],m[1])); T[n]+=float(ms)/len(log);X[n]+=float(x)/len(log)
        elif k.startswith('draws'): D['all']+=float(ms)/len(log)
cmds=[(i,n,r,w) for i,L in enumerate(F) for n,r,w in L]; nd=sum(c[1].startswith('draw') for c in cmds); print('draws %.2f ms in %d commands'%(D['all'],nd))
have=C.Counter(c[1] for c in cmds)
cost=lambda n: D['all']/nd if n.startswith('draw') else T[n]/max(have[n],X[n],1)   # (never more than the program takes in a frame)
def keys(s):
    for x in s:
        if isinstance(x,str): yield x
        elif x[1]-x[0]<=0x400000:
            for g in range(x[0]>>12,(x[1]+4095)>>12): yield g
lw={};lr=C.defaultdict(lambda:-1);need=[-1]*len(cmds);first=[len(cmds)]*len(cmds)
for k,(i,n,r,w) in enumerate(cmds):
    kr=set(keys(r));kw=set(keys(w)); p=[lw[x] for x in kr|kw if x in lw]+[lr[x] for x in kw if lr[x]>=0]
    need[k]=max(p,default=-1)
    for q in p: first[q]=min(first[q],k)
    for x in kr: lr[x]=k
    for x in kw: lw[x]=k
pre=[0.0]
for c in cmds: pre.append(pre[-1]+(cost(c[1]) if c[1].startswith('draw') else 0))
# passes: the same or neighbouring compute, in one list, that hangs together
P=[];
for k,c in enumerate(cmds):
    if c[1].startswith('draw'): P.append(None); continue
    if P and P[-1] and P[-1][-1]==k-1 and cmds[k-1][0]==c[0]: P[-1].append(k); P.append(P[-1])
    else: P.append([k])
seen=set();R=[]
for g in P:
    if not g or id(g) in seen: continue
    seen.add(id(g)); s=set(g); ms=sum(cost(cmds[k][1]) for k in g)
    e=max((need[k] for k in g if need[k] not in s),default=-1)
    u=min(min((first[k] for k in g if first[k] not in s),default=len(cmds)-1),len(cmds)-1)
    R.append((ms,len(g),cmds[g[0]][0],cmds[g[0]][1],cmds[g[-1]][1],pre[g[0]]-pre[e+1],pre[u]-pre[g[-1]+1],cmds[e][1] if e>=0 else '-',cmds[u][1]))
print('compute %.2f ms in %d stretches'%(sum(r[0] for r in R),len(R)))
print('   ms jobs list | draws it could go beside: before it, behind it (ms) | first ... last | needs | first needed by')
for r in sorted(R,reverse=True)[:26]: print('%5.2f %4d %3d | %5.2f %5.2f | %s ... %s | %s | %s'%(r[0],r[1],r[2],r[5],r[6],r[3][:34],r[4][:34],r[7][:30],r[8][:34]))
free=[r for r in R if max(r[5],r[6])>=.5*r[0] and r[0]>=.1]; print('of at least 0.1 ms with draws beside for half of it: %.2f ms in %d stretches'%(sum(r[0] for r in free),len(free)))
