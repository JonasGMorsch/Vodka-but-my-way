"""12/27: what the slow frames of a drive are made of, from the renderer's file of single frames (LARP_PC_RENDER_TIMES_FILE).
usage: slow_kinds.py <file> [slow from ms=quantile .95] [kinds=14]"""
import sys,re,statistics as S,collections as C
N={};F=[]
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    if l[0]=='K': _,k,n=l.rstrip('\n').split(' ',2); N[k]=n
    elif l[0]=='F':
        p=l.split(); F.append((float(p[2]),float(p[3]),float(p[4]),{x.split('=')[0]:float(x.split('=')[1]) for x in p[5:] if not x.startswith('made=')},next(([int(v) for v in x[5:].split(',')] for x in p[5:] if x.startswith('made=')),[0]*6)))
# (The drive: longest stretch in which every frame of 60 took under 60 ms and the card worked 20 ms and more.)
ok=[25<f[0]<60 and f[1]>18 for f in F]; best=(0,0);a=0;bad=0
for i,o in enumerate(ok+[False]*400):
    bad=0 if o else bad+1
    if o and bad==0 and a is None: a=i
    if bad>120:
        if a is not None and i-120-a>best[1]-best[0]: best=(a,i-120)
        a=None
G=[f for f,o in zip(F[best[0]:best[1]],ok[best[0]:best[1]]) if o]; print(len(F),'frames in the file,',len(G),'of the drive')
G=G[30:]; D=sorted(f[0] for f in G); q=float(sys.argv[2]) if len(sys.argv)>2 and float(sys.argv[2])>1 else D[int(len(D)*.95)]
# (A frame's times lie in the line it was through with; its length is seen there or one line later: the card's own work decides, so that sorts.)
W=sorted(G,key=lambda f:f[1]); n=len(W); mid=W[n//4:3*n//4]; slow=W[int(n*.95):]
print('length of a frame: median %.1f, 95%% %.1f, 99%% %.1f ms; graphics work: median %.1f, slowest 5%% from %.1f to %.1f'%(S.median(D),D[int(len(D)*.95)],D[int(len(D)*.99)],W[n//2][1],slow[0][1],slow[-1][1]))
def mean(g): 
    c=C.Counter()
    for f in g:
        for k,v in f[3].items(): c[k]+=v
    return {k:v/len(g) for k,v in c.items()}
A,B=mean(mid),mean(slow); K=int(sys.argv[3]) if len(sys.argv)>3 else 14
print('slow frames by work: graphics +%.2f, compute +%.2f'%(S.mean(f[1] for f in slow)-S.mean(f[1] for f in mid),S.mean(f[2] for f in slow)-S.mean(f[2] for f in mid)))
for k in sorted(set(A)|set(B),key=lambda k:A.get(k,0)-B.get(k,0))[:K]: print('  %+.2f ms (%.2f -> %.2f) q%s %s'%(B.get(k,0)-A.get(k,0),A.get(k,0),B.get(k,0),k[0],N.get(k[1:],'?')[:120]))
R=[k for k in set(A)|set(B) if 'structures for rays' in N.get(k[1:],'')]; tot=lambda f:sum(f[3].get(k,0) for k in R)
Y=sorted(G,key=tot); print('structures: median %.2f, 95%% %.2f, most %.2f ms'%(tot(Y[n//2]),tot(Y[int(n*.95)]),tot(Y[-1])))
for name,g in (('usual',Y[n//4:3*n//4]),('slow',Y[int(n*.95):])):
    m=mean(g); print('  %s: '%name+', '.join('%s %.2f'%(N[k[1:]].replace('structures for rays','').strip(', ') or 'triangles',m.get(k,0)) for k in sorted(R)))
ix={id(f):i for i,f in enumerate(G)}
for lag in range(0,5):
    x=[(tot(f),G[i-lag][4]) for f in G if (i:=ix[id(f)])>=lag]; cor=[]
    for j in range(6):
        u=[a for a,_ in x]; v=[b[j] for _,b in x]; cor.append(S.correlation(u,v) if len(set(v))>1 else 0)
    print('  lag %d: correlation with built %.2f, their triangles %.2f, updated %.2f, their triangles %.2f, instances %.2f, made smaller %.2f'%(lag,*cor))
