"""The light cache job by job, in the order it ran: its time, the latest thing of its own frame it needs (outside the cache), and what else of the frame from list 27 on it reads.
usage: cache_early.py <victory.log>"""
import re,sys,collections as C
log=sys.argv[1]; sys.argv=['x','sheet1/f-2-list.txt',log]; src=open('chain2.py').read().split('# passes:')[0]; exec(src)
d=C.Counter()
for c in cmds:
    if c[1].startswith('draw'): d[c[0]]+=cost(c[1])
print('ms of draws by list:',' '.join('%d:%.2f'%(i,v) for i,v in sorted(d.items()) if v>=.05))
mine=[k for k,c in enumerate(cmds) if re.match(r'CS_(IrradianceCache|Primary)_',c[1])]; S=set(mine); print(len(mine),'jobs, %.2f ms'%sum(cost(cmds[k][1]) for k in mine))
W={};late=set()
for k,(i,n,r,w) in enumerate(cmds):
    kr=set(keys(r));kw=set(keys(w))
    if k in S:
        out=C.defaultdict(set);tied=False
        for x in kr:
            q=W.get(x)
            if q is None: continue
            if q in S: tied|=q in late
            elif cmds[q][0]>=27: out[cmds[q][1][:34]].add(x if isinstance(x,str) else '%x'%(x<<12))
        if out or tied: late.add(k)
        print('%2d %.3f %-46s %s %s'%(i,cost(n),n[:46],'LATE' if k in late else 'free','; '.join('%s: %s'%(a,','.join(sorted(b)[:3])) for a,b in list(out.items())[:4])))
    for x in kw: W[x]=k
print('free of the frame from list 27 on: %.2f ms; tied to it: %.2f ms'%(sum(cost(cmds[k][1]) for k in mine if k not in late),sum(cost(cmds[k][1]) for k in late)))
