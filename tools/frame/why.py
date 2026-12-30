"""Why one list of a written-down frame has to wait for another: the bytes and textures they share. usage: why.py <list> <first> <second>"""
import sys,io,contextlib,collections as C
exec(open('cut_at.py').read().split("print('shadow map'")[0].split('"""',2)[2])
lw={};lr=C.defaultdict(set);bad={};seen=C.Counter()
for k in range(n):
    i=cmds[k][0]
    if i<a or i>lm: continue
    why=None
    if i not in S:
        for x in KR[k]|KW[k]:
            if lw.get(x) in bad: why=('RAW' if x in KR[k] else 'WAW',x,lw[x])
        for x in KW[k]:
            for q in lr[x]:
                if q in bad and not why: why=('WAR',x,q)
    if i in S or why: bad[k]=why
    if why:
        q=why[2]; key=(i,cmds[k][1][:34],why[0],why[1] if isinstance(why[1],str) else hex(why[1]<<12),cmds[q][0],cmds[q][1][:34]); seen[key]+=w[k]
    for x in KR[k]: lr[x].add(k)
    for x in KW[k]: lw[x]=k;lr[x]=set()
for x in list(seen.items())[:26]: 
    if x[0][0]>32: print('%.3f'%x[1],x[0])
