"""The frame's first lists, stretch by stretch: compute that needs nothing drawn before it in this frame, its time, and the first draw or job on the graphics queue that needs it.
usage: early.py <victory.log> <last list>"""
import re,sys,collections as C
log,last=sys.argv[1],int(sys.argv[2])
sys.argv=['x','sheet1/f-2-list.txt',log]; src=open('chain2.py').read().split('# passes:')[0]; exec(src)
cut=[k for k,c in enumerate(cmds) if c[0]<=last]; print('lists 0 to',last,': %.2f ms of draws, %.2f ms of compute'%(sum(cost(cmds[k][1]) for k in cut if cmds[k][1].startswith('draw')),sum(cost(cmds[k][1]) for k in cut if not cmds[k][1].startswith('draw'))))
# what may go: compute whose every need is itself something that goes (or nothing of this frame)
wl={};rl=C.defaultdict(list);go=set();why=C.Counter()
for k in cut:
    i,n,r,w=cmds[k]; kr=set(keys(r));kw=set(keys(w)); p={wl[x] for x in kr|kw if x in wl}|{q for x in kw for q in rl[x]}
    if not n.startswith('draw'):
        bad=[q for q in p if q not in go]
        if not bad: go.add(k)
        else: why[(n[:40],cmds[max(bad)][1][:40])]+=cost(n)
    for x in kr: rl[x].append(k)
    for x in kw: wl[x]=k; rl[x]=[]
print('may go: %d jobs, %.2f ms'%(len(go),sum(cost(cmds[k][1]) for k in go)))
by=C.OrderedDict()
for k in sorted(go): by.setdefault(cmds[k][0],[]).append(k)
for i,g in by.items():
    s=set(go); u=min((first[k] for k in g if first[k] not in s),default=len(cmds)-1); u=min(u,len(cmds)-1); t=C.Counter()
    for k in g: t[cmds[k][1][:36]]+=cost(cmds[k][1])
    print(' list %2d %3d jobs %.2f ms | first needed by list %d %s, after %.2f ms of draws | %s'%(i,len(g),sum(t.values()),cmds[u][0],cmds[u][1][:34],pre[u]-pre[g[0]],', '.join('%s %.2f'%x for x in t.most_common(4))))
print('held back by:'); [print('  %.2f ms %s <- %s'%(v,a,b)) for (a,b),v in why.most_common(10)]
