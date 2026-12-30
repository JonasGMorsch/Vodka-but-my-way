"""The shadow maps moved behind the small list of surfaces: finds both by what they do, in any written frame. usage: cut_at.py <list> <log>"""
import sys,io,contextlib,collections as C,re
exec(open('critical.py',encoding='utf8').read().split("show('all',path())")[0].split('"""',2)[2])
raw=open(sys.argv[1],encoding='utf8',errors='replace').read()
sz=C.Counter();by=C.defaultdict(C.Counter)
for k in range(n):
    if isd[k]:
        t=re.findall(r'(tex\d+):(\w+)',cmds[k][1])
        if t and len({x for x,_ in t})==1 and all(y.startswith('D') and y!='DepthRead' for _,y in t): by[t[0][0]][cmds[k][0]]+=1
mask=next(k for k in range(n) if cmds[k][1].startswith('CS_ShadowRenderTiledCascades'))
sh=max((t for t in by if t in cmds[mask][2]and t!='tex32'),key=lambda t:sum(by[t].values())); S=sorted(i for i in by[sh] if by[sh][i]>5); a=S[0]; lm=cmds[mask][0]
print('shadow map',sh,'drawn in lists',S,'| masks in list',lm)
lw={};lr=C.defaultdict(set);bad=set();free=C.Counter();tot=C.Counter();first=None;pre=0;seq=[]
for k in range(n):
    i=cmds[k][0]
    if i<a or i>lm: continue
    b=i in S or any(lw.get(x) in bad for x in KR[k]|KW[k]) or any(q in bad for x in KW[k] for q in lr[x])
    if b: bad.add(k)
    if i not in S:
        tot[i]+=w[k]; free[i]+=0 if b else w[k]
        if i==lm:
            if b and first is None: first=k
            if first is None: pre+=w[k]
    for x in KR[k]: lr[x].add(k)
    for x in KW[k]: lw[x]=k;lr[x]=set()
print('shadow draws %.2f ms'%sum(w[k] for k in range(n) if cmds[k][0] in S))
print('free, by list:',{i:'%.2f of %.2f'%(free[i],tot[i]) for i in tot if tot[i]>.005})
at=sum(cmds[k][0]==lm for k in range(first)); print('list %d: %.2f ms before the first that waits: its command %d, %s'%(lm,pre,at,cmds[first][1]))
if '-v' in sys.argv:
    for k in [k for k in bad if cmds[k][0] not in S and cmds[k][0]<lm][:12]: print('  held:',cmds[k][0],cmds[k][1][:50],'%.3f'%w[k])
    late=[k for k in range(first,n) if cmds[k][0]==lm and k not in bad and w[k]>.02]; print('  free behind it:',[(cmds[k][1][:30],round(w[k],2)) for k in late])
