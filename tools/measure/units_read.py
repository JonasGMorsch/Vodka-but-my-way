"""How full the card's units were over a recorded frame. usage: units_read.py <u-n.txt>… [--rows 40]
File: C names, T time values…, M queue from to what (render/units.rs). Level counters come as changes: added up here."""
import sys,bisect,collections as C
import numpy as np
rows=40; F=[]; a=sys.argv[1:]
while a:
    x=a.pop(0)
    if x=='--rows': rows=int(a.pop(0))
    else: F.append(x)
SE=3; FULL=640*SE; SIMD=40*SE; CYC=4096
def load(f):
    n=[];T=[];M=[]
    for l in open(f,encoding='utf8',errors='replace'):
        if l[0]=='C': n=l.split()[1:]
        elif l[0]=='T': T.append([int(x) for x in l.split()[1:]])
        elif l[0]=='M': p=l.rstrip('\n').split(' ',4); M.append((int(p[1]),int(p[2]),int(p[3]),p[4] if len(p)>4 else ''))
    A=np.array(T,dtype=np.uint64); v=A[:,1:].astype(np.int64); D=C.OrderedDict()
    for i,k in enumerate(n):
        if i>=v.shape[1]: break
        x=v[:,i]
        if 'LEVEL' in k: x=np.cumsum(np.where(x>=1<<31,x-(1<<32),x)); x=x-min(0,x.min())
        key=''.join('' if (c.isdigit() and j<7) else c for j,c in enumerate(k)); D[key]=D.get(key,0)+x
    return A[:,0].astype(np.int64),D,M
for f in F:
    t,D,M=load(f)
    if len(t)<10: print(f,'too short'); continue
    ms=(t[-1]-t[0])/1e5; dt=np.diff(t,append=t[-1]+(t[-1]-t[-2]))/1e5
    print('\n== %s: %.2f ms, %d times (%.2f us each), %d marks'%(f.split('/')[-1].split('\\')[-1],ms,len(t),np.median(dt)*1000,len(M)))
    lv=next((k for k in D if 'LEVEL' in k),None); va=next((k for k in D if 'INST_CYCLES' in k),None)
    for k,x in D.items(): print('  %-34s mean %10.1f  max %8d  %s'%(k,(x*dt).sum()/dt.sum(),x.max(), '%.1f%% of full'%(100*(x*dt).sum()/dt.sum()/FULL) if 'LEVEL' in k else '%.1f%% of all SIMDs'%(100*x.mean()/CYC/SIMD) if 'INST_CYCLES' in k else ''))
    L=D[lv]/FULL; V=D[va]/CYC/SIMD
    for what,x in (('waves',L),('calculating',V)):
        e=[0,.01,.05,.1,.2,.3,.5,.7,2]; print('  %-11s ms by how full: '%what+'  '.join('%g-%g%%: %.2f'%(a*100,min(b,1)*100,dt[(x>=a)&(x<b)].sum()) for a,b in zip(e,e[1:])))
    G=sorted(m[1:] for m in M if m[0]==0 and m[2]>t[0] and m[1]<t[-1])
    if not G: continue
    K=C.defaultdict(lambda:[0,0.,0.,0.,0.]); at=[g[0] for g in G]; no=[0,0.,0.,0.,0.]
    for i,x in enumerate(t):
        j=bisect.bisect_right(at,x)-1
        s=K[G[j][2][:70] or '?'] if j>=0 and G[j][1]>=x else no
        s[1]+=dt[i]; s[2]+=L[i]*dt[i]; s[3]+=V[i]*dt[i]; s[4]+=dt[i]*(L[i]<.05)
    for g in G: K[g[2][:70] or '?'][0]+=1
    K['(between lists)']=no
    print('  %6s %6s %6s %7s %8s  %s'%('ms','waves%','calc%','lost ms','<5% ms','graphics queue, by what the list said (lost = ms x (1 - waves))'))
    for k,s in sorted(K.items(),key=lambda x:-(x[1][1]-x[1][2]))[:rows]:
        if s[1]: print('  %6.3f %6.1f %6.1f %7.3f %8.3f  %4d x %s'%(s[1],100*s[2]/s[1],100*s[3]/s[1],s[1]-s[2],s[4],s[0],k))
