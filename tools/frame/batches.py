"""Compute between graphics: waits as they are, and if independent work shared them. usage: batches.py <list> <log>"""
import re,sys,collections as C
exec(open('movable.py').read().split("geo=[")[0].split('"""',2)[2])
raw=[l for l in open(sys.argv[1],encoding='utf8',errors='replace').read().split('\n') if re.match(r'\d+\.\d+ ',l)]
ids=[];
for l in raw:
    i=int(l.split('.')[0])
    if i not in ids: ids.append(i)
order=sorted(range(len(raw)),key=lambda j:(ids.index(int(raw[j].split('.')[0])),j)); raw=[raw[j] for j in order]; assert len(raw)==len(cmds)
runs=[];cur=[]
for k,(c,l) in enumerate(zip(cmds,raw)):
    if c[1].startswith('draw') or cur and cmds[cur[-1]][0]!=c[0]:
        if cur: runs.append(cur)
        cur=[]
    if not c[1].startswith('draw'): cur.append(k)
if cur: runs.append(cur)
A=C.Counter(); top=[]
for r in runs:
    # as it is: pieces between waits, each as long as its longest
    now=0;m=0;w=0
    for k in r:
        if ' WAIT ' in raw[k]: now+=m;m=0;w+=1
        m=max(m,cost(cmds[k][1]))
    now+=m
    lw={};lr={};lev={};fin={}
    for k in r:
        kr=list(keys(cmds[k][2]));kw=list(keys(cmds[k][3])); p=[lw[x] for x in kr if x in lw]+[lw[x] for x in kw if x in lw]+[lr[x] for x in kw if x in lr]
        lev[k]=1+max([lev[q] for q in p],default=0); fin[k]=cost(cmds[k][1])+max([fin[q] for q in p],default=0)
        for x in kr: 
            if x not in lr or lev[k]>lev[lr[x]]: lr[x]=k
        for x in kw: lw[x]=k
    L=C.defaultdict(float)
    for k in r: L[lev[k]]=max(L[lev[k]],cost(cmds[k][1]))
    b=sum(L.values()); A['runs']+=1;A['jobs']+=len(r);A['waits now']+=w;A['waits batched']+=max(0,len(L)-1);A['ms now']+=now;A['ms batched']+=b;A['ms, nothing but dependencies']+=max(fin.values()); top.append((now-b,len(r),w,len(L)-1,cmds[r[0]][0],cmds[r[0]][1],cmds[r[-1]][1]))
print({k:round(v,2) for k,v in A.items()})
for t in sorted(top,reverse=True)[:12]: print('%.3f ms less: %d jobs, waits %d -> %d, list %d, %s … %s'%t)
