"""The light cache (CS_IrradianceCache_*, CS_Primary_*) of frame N on a queue of its own: what it needs from its frame, who needs it, and what it shares with
N+1's first lists. In the order the lists ran."""
import collections as C,re,sys
sys.argv=['x','36','13']; src=open('clash3.py').read().split("a,b=int")[0]; exec(src)
G=12
def grains(s):
    for x in s:
        if isinstance(x,str): yield x
        elif x[1]-x[0]<=0x400000:
            for g in range(x[0]>>12,(x[1]+4095)>>12): yield g
A=ran('sheet1/f-1-list.txt');B=ran('sheet1/f-2-list.txt')
cmds=[(i,n,set(grains(r)),set(grains(w))) for i,L in enumerate(A) for n,r,w in L]
mine=[k for k,c in enumerate(cmds) if re.match(r'CS_(IrradianceCache|Primary)_',c[1])]; S=set(mine)
print(len(mine),'jobs of the light cache, in lists',dict(C.Counter(cmds[k][0] for k in mine)))
R=set().union(*(cmds[k][2] for k in mine));W=set().union(*(cmds[k][3] for k in mine))
lo,hi=mine[0],mine[-1]
def show(t,D,n=16):
    print('==',t,len(D)); 
    for (i,name),v in sorted(D.items())[:n]: print('   list %d %-44s by %s'%(i,name[:44],', '.join(sorted(v)[:4])[:90]))
kk=lambda g:g if isinstance(g,str) else '%x'%(g<<12)
need=C.defaultdict(set);use=C.defaultdict(set)
for k,(i,n,r,w) in enumerate(cmds):
    if k in S: continue
    if k<hi:
        for g in w&(R|W):
            if any(j>k and (g in cmds[j][2] or g in cmds[j][3]) for j in mine): need[i,n].add(kk(g))
    if k>lo:
        for g in (r|w)&W:
            if any(j<k and g in cmds[j][3] for j in mine): use[i,n].add(kk(g))
show('needs from its own frame:',{k:v for k,v in need.items()},22); print('   last of these in list',max(i for i,_ in need))
show('used by its own frame:',use,22)
for upto in (1,4,13):
    nr=set();nw=set()
    for L in B[:upto+1]:
        for n,r,w in L: nr|=set(grains(r));nw|=set(grains(w))
    a=nw&(R|W);b=nr&W; print("N+1's lists 0 to %d: writes over %d of what it uses (%s), reads %d of what it makes (%s)"%(upto,len(a),', '.join(kk(g) for g in list(a)[:8]),len(b),', '.join(kk(g) for g in list(b)[:6])))
