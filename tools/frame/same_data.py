"""A frame written down in the new order: does every read find what the same command wrote as in the engine's order? (Bytes and textures.) usage: same_data.py <f-n-list.txt>"""
import sys,swap,numpy as np,collections as C,time
f=sys.argv[1]; L=swap.load(f); ran=open(f,encoding='utf8',errors='replace').readline().split()[1:]
has=lambda i,n: any(c[0].startswith(n) for c in L[i])
import re
raw=C.defaultdict(list); num0={x.lstrip('c'):i for i,x in enumerate(ran)}
for l in open(f,encoding='utf8',errors='replace'):
    m=re.match(r'(\d+)\.\d+ ',l)
    if m and m[1] in num0: raw[num0[m[1]]].append(l)
def lamp(i):
    d=0
    for l,c in zip(raw[i],L[i]):
        t=re.search(r' TO \[([^\]]*)\]',l)
        if t:
            if not re.fullmatch(r'tex\d+:Depth\s*',t[1]): return False
            d+=1
        elif not c[0].startswith('CS_BatchCull'): return False
    return d>0
S=[i for i in range(len(L)) if any('ParaboloidShadows' in c[0] for c in L[i]) or lamp(i)]
if not S: sys.exit('no shadow maps')
if any(has(S[-1]+1,x) for x in ('PuddleDetectCS',)): S.append(S[-1]+1)
part=[i for i in range(S[-1]+1,S[-1]+3) if i<len(L) and L[i] and ran[i][0]!='c' and L[i][0][0].startswith('clear targets 11111111 depth true')][:1]
m0=next(i for i in range(len(L)) if has(i,'CS_ClearScreenTilesArgs')); first=next((i for i in range(m0-3,m0+1) if has(i,'CS_UpdateDecalArgs')),m0)
if m0>S[0]: sys.exit('engine order: nothing to compare')
over=[i for i in range(first,S[0]) if ran[i][0]!='c']; tail=[i for i in over if i>m0]
new=list(range(len(L))); rest=[i for i in new if i not in S+part]
old=[]
for i in rest:
    if i==first: old+=S
    if part and i==(tail[0] if tail else S[0]): old+=part
    old.append(i)
if part and part[0] not in old: k=old.index(m0)+1; old[k:k]=part
print('held',S,'particles',part,'overtook',over); assert sorted(old)==new
cmds={i:[(i,k) for k in range(len(L[i]))] for i in new}; num={}; allc=[]
for i in new:
    for k in range(len(L[i])): num[i,k]=len(allc); allc.append((i,k))
pts=np.unique(np.array([x for l in L for c in l for a,b,w in c[2] if b-a<=1<<26 for x in (a,b)],dtype=np.int64)); T0=time.time()
idx=lambda x:int(np.searchsorted(pts,x))
R=[[[(idx(a),idx(b),w) for a,b,w in c[2] if b-a<=1<<26] for c in l] for l in L]
def run(order):
    last=np.full(len(pts),-1,np.int32); tex={}; seen={}
    for i in order:
        for k,c in enumerate(L[i]):
            me=num[i,k]; s=[]
            for a,b,w in R[i][k]:
                if not w: s.append((a,b,last[a:b].copy() if b-a>1 else int(last[a])))
            for t,m in c[1].items():
                if 'r' in m or 'w' in m: s.append((t,tuple(tex.get(t,()))[-1:]))
            seen[me]=s
            for a,b,w in R[i][k]:
                if w: last[a:b]=me
            for t,m in c[1].items():
                if 'w' in m: tex[t]=(me,)
    return seen
A,B=run(old),run(new); bad=C.Counter(); 
for me in A:
    for x,y in zip(A[me],B[me]):
        same=(x[1]==y[1]) if isinstance(x[0],str) else np.array_equal(x[2],y[2])
        if not same:
            i,k=allc[me]
            if isinstance(x[0],str): n=lambda v:'%d %s'%(allc[v[0]][0],L[allc[v[0]][0]][allc[v[0]][1]][0][:30]) if v else '-'; bad[(i,L[i][k][0][:36],x[0],'was',n(x[1]),'now',n(y[1]))]+=1
            else:
                p=np.atleast_1d(x[2]);q=np.atleast_1d(y[2]); d=np.nonzero(p!=q)[0][0]; n=lambda v:'%d %s'%(allc[v][0],L[allc[v][0]][allc[v][1]][0][:30]) if v>=0 else '-'
                bad[(i,L[i][k][0][:36],hex(int(pts[x[0]+d])),'was',n(int(p[d])),'now',n(int(q[d])))]+=1
print('%d commands, %d reads find another writer (%.0f s)'%(len(allc),sum(bad.values()),time.time()-T0))
for k,v in bad.most_common(24): print('  ',v,k)
