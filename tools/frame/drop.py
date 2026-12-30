"""Jobs stay in order; a wait goes when nothing since the last kept one shares anything with what follows. usage: drop.py <list> <log>"""
import sys
exec(open('batches.py').read().split("A=C.Counter(); top=[]")[0].split('"""',2)[2])
A=C.Counter(); top=[]
for r in runs:
    now=0;m=0
    for k in r:
        if ' WAIT ' in raw[k]: now+=m;m=0
        m=max(m,cost(cmds[k][1]))
    now+=m
    new=0;m=0;W=set();R=set();kept=gone=0;who=[];first=True
    for k in r:
        kr=set(keys(cmds[k][2]));kw=set(keys(cmds[k][3]))
        if ' WAIT ' in raw[k]:
            # (what the engine asks for is dropped only where the bindings show no tie; a command with no bindings at all keeps it)
            if first or W&(kr|kw) or R&kw or not (kr or kw): first=False; new+=m;m=0;W=set();R=set();kept+=1
            else: gone+=1; who.append(cmds[k][1])
        W|=kw;R|=kr;m=max(m,cost(cmds[k][1]))
    new+=m
    A['waits']+=kept+gone;A['gone']+=gone;A['now']+=now;A['new']+=new
    top.append((now-new,len(r),kept+gone,kept,cmds[r[0]][0],cmds[r[0]][1],who))
print({k:round(v,2) for k,v in A.items()})
for t in sorted(top,reverse=True,key=lambda t:t[0])[:16]: print('%.3f ms less: %d jobs, waits %d -> %d, list %d, %s: %s'%(t[:6]+(' '.join(x[:30] for x in t[6])[:230],)))
