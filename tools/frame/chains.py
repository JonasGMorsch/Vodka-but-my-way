"""Whole stretches of compute that hang on nothing near and are needed late. usage: chains.py <list> <log>"""
import re,sys,collections as C
exec(open('batches.py').read().split("A=C.Counter(); top=[]")[0].split('"""',2)[2])
# split runs further where a list's stretch begins something else: by connected parts (what shares anything written)
W={};Rd=C.defaultdict(list)
owner={}
parts=[]
for r in runs:
    p={k:k for k in r}
    def f(x):
        while p[x]!=x: p[x]=p[p[x]]; x=p[x]
        return x
    lw={}
    for k in r:
        for x in keys(cmds[k][2]):
            if x in lw: p[f(k)]=f(lw[x])
        for x in keys(cmds[k][3]):
            if x in lw: p[f(k)]=f(lw[x])
            lw[x]=k
    g=C.defaultdict(list)
    for k in r: g[f(k)].append(k)
    parts+=list(g.values())
wr=C.defaultdict(list);rd=C.defaultdict(list)
for k,(i,n,r,w) in enumerate(cmds):
    for x in set(keys(r)): rd[x].append(k)
    for x in set(keys(w)): wr[x].append(k)
import bisect
Z=[]
for g in parts:
    s=set(g); a=min(g);b=max(g); before=-1;after=10**9
    for k in g:
        kr=set(keys(cmds[k][2]));kw=set(keys(cmds[k][3]))
        for x in kr|kw:
            for q in wr[x]:
                if q in s: continue
                if q<a: before=max(before,q)
                elif q>b: after=min(after,q)
        for x in kw:
            for q in rd[x]:
                if q in s: continue
                if q<a: before=max(before,q)
                elif q>b: after=min(after,q)
    ms=sum(cost(cmds[k][1]) for k in g); i=cmds[a][0]; e=cmds[before][0] if before>=0 else -1; u=cmds[after][0] if after<10**9 else 99
    Z.append((ms,len(g),e,i,u,cmds[a][1],cmds[b][1],cmds[before][1] if before>=0 else '-',cmds[after][1] if after<10**9 else '-'))
print('ms, jobs, after list / in list / before list: first … last | hangs on | first needed by')
for z in sorted(Z,reverse=True):
    if z[0]>=.04 and z[4]-z[2]>=4: print('%.3f %3d  %3d / %3d / %3d  %s … %s | %s | %s'%tuple(x[:46] if isinstance(x,str) else x for x in z))
