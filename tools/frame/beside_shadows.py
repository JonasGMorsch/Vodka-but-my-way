"""Which compute behind the shadow maps does not hang on them (directly or through others), so it could run beside them on a compute queue.
usage: beside_shadows.py <list> <log> <first list drawn> <last list drawn> <last list looked at>"""
import sys,io,contextlib,collections as C
exec(open('critical.py',encoding='utf8').read().split("show('all',path())")[0].split('"""',2)[2])
a,b,z=map(int,sys.argv[3:6])
def run(waw):
    lw={};lr=C.defaultdict(set);bad={};R=[]
    for k in range(n):
        i=cmds[k][0]
        if i<a: continue
        if i>z: break
        why=None
        for x in KR[k]|KW[k]:
            q=lw.get(x)
            if q is not None and q in bad: why=('reads' if x in KR[k] else 'writes over',x,q);break
        if why is None and waw:
            for x in KW[k]:
                q=next((q for q in lr[x] if q in bad),None)
                if q is not None: why=('writes what is read:',x,q);break
        if a<=i<=b or isd[k]: bad[k]=why or ('draw',None,k)
        elif why: bad[k]=why
        else: R.append(k)
        for x in KR[k]: lr[x].add(k)
        for x in KW[k]: lw[x]=k; lr[x]=set()
    return R,bad
for waw in (True,False):
    R,bad=run(waw); L=C.Counter();T_=C.Counter();NM=C.defaultdict(C.Counter)
    for k in R: L[cmds[k][0]]+=w[k];NM[cmds[k][0]][cmds[k][1][:34]]+=w[k]
    for k in range(n):
        if b<cmds[k][0]<=z and not isd[k]: T_[cmds[k][0]]+=w[k]
    print('\n== %s: %.2f ms of %.2f'%('as it is' if waw else 'with places of their own for what is overwritten',sum(L.values()),sum(T_.values())))
    for i in sorted(T_): print('  list %d: %.2f of %.2f  %s'%(i,L[i],T_[i],', '.join('%s %.2f'%x for x in NM[i].most_common(7))))
    B=C.Counter()
    for k,v in bad.items():
        if cmds[k][0]>b and not isd[k] and v[2] is not None and (cmds[v[2]][0]<=b or isd[v[2]]): B[(cmds[k][1][:32],v[0],v[1] if isinstance(v[1],str) else hex(v[1]<<12) if v[1] else '',cmds[v[2]][1][:34],cmds[v[2]][0])]+=w[k]
    print('  held back at first hand by:'); 
    for x,v in B.most_common(16): print('   %.2f %s'%(v,x))
