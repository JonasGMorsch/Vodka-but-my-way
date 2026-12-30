"""Where the samples of bin\\miss_at_flight.ps1 fall: by module, then for one module by function and by exact instruction (12/23).
usage: py -3.11 -I miss_where.py <dumper text> [module part=larp-image-b99f] [image dll for function starts]"""
import sys,struct,bisect,collections as C
P='larp-134-v6.exe ('; want=sys.argv[2] if len(sys.argv)>2 else 'larp-image-b99f'
mods=C.Counter(); at=C.Counter(); thr=C.defaultdict(C.Counter); base=None; names={}; path=None; secs=[None,None]
for l in open(sys.argv[1],errors='replace'):
    s=l.lstrip()
    if s.startswith('PmcInterrupt,') and P in s:
        p=[x.strip() for x in s.split(',')]; m=p[6].split('!')[0]; mods[m]+=1
        secs=[secs[0] or int(p[1]),int(p[1])]
        if want in m: a=int(p[4],16); at[a]+=1; thr[a][p[3]]+=1
    elif s.startswith(('I-DCStart,','I-Start,')) and want in s and P in s:
        p=[x.strip() for x in s.split(',')]; base=int(p[3],16); path=p[8].strip('"')
n=sum(mods.values()); S=(secs[1]-secs[0])/1e6
print('%d samples in %.1f s'%(n,S))
for m,c in mods.most_common(14): print('  %5.1f%% %s'%(100*c/n,m))
f=(sys.argv[3] if len(sys.argv)>3 else path.replace('\\Device\\HarddiskVolume1','D:')); d=open(f,'rb').read()
pe=struct.unpack_from('<I',d,60)[0]; ns=struct.unpack_from('<H',d,pe+6)[0]; oh=struct.unpack_from('<H',d,pe+20)[0]
sec=[struct.unpack_from('<IIII',d,pe+24+oh+40*i+8) for i in range(ns)]
off=lambda r: next(ro+r-va for vs,va,rs,ro in sec if va<=r<va+max(vs,rs))
xr,xs=struct.unpack_from('<II',d,pe+24+112+8*3); o=off(xr)
fn=sorted(struct.unpack_from('<III',d,o+12*i)[:3] for i in range(xs//12)); st=[x[0] for x in fn]
def root(r):
    i=bisect.bisect_right(st,r)-1
    if i<0 or r>=fn[i][1]: return r&~63
    b,e,u=fn[i]
    for _ in range(8):       # a chained piece belongs to its parent
        q=off(u); 
        if not d[q]>>3&4: break
        k=d[q+2]; q+=4+2*((k+1)&~1); b,e,u=struct.unpack_from('<III',d,q)
    return b
F=C.Counter(); I=C.defaultdict(C.Counter)
for a,c in at.items(): r=a-base; g=root(r); F[g]+=c; I[g][r]+=c
t=sum(F.values()); print('module: %d samples, base %#x, %d functions hit, %d addresses'%(t,base,len(F),len(at)))
run=0
for i,(g,c) in enumerate(F.most_common(60)):
    run+=c; print('%2d %8x %5.2f%% (cum %4.1f%%)  '%(i+1,g,100*c/t,100*run/t)+' '.join('%x:%.2f'%(r,100*k/t) for r,k in I[g].most_common(6)))
cum=[c for _,c in at.most_common()]
for k in (10,50,100,300,1000,3000): print('top %d instructions: %.1f%%'%(k,100*sum(cum[:k])/t))
