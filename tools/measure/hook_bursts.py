# per 50 ms of a trace: ms spent under each of our hooks on one thread (or all), to see which swell when the camera starts. usage: hook_bursts.py <pkl> <tid|all> <from s> <to s> <regex of functions>
import pickle,re,sys,collections as C
D=pickle.load(open(sys.argv[1],'rb')); F,st,cs=D['F'],D['st'],D['cs']; R=re.compile(sys.argv[5]); a,b=float(sys.argv[3]),float(sys.argv[4]); W=.05
def nm(f):
    for _ in range(5): f=re.sub(r'<[^<>]*>','',f)
    return f.split('!',1)[-1].split('::')[-2:]
N=['::'.join(nm(f)) for f in F]; t0=min(c[0] for c in cs); keys=list(D['sm']); I=C.defaultdict(C.Counter); tot=C.Counter()
ids={i:N[i] for i,f in enumerate(F) if R.search(f)}
print('sample key example',keys[0], 'thread filter',sys.argv[2])
for k in keys:
    t=(k[0]-t0)/1e6; 
    if not a<=t<b or (sys.argv[2]!='all' and str(k[1])!=sys.argv[2]): continue
    v=st.get(k)
    if not v: continue
    w=int((t-a)/W); tot[w]+=1
    for n in {ids[x] for x in v if x in ids}: I[n][w]+=1
n=int((b-a)/W+.5); S=1.0 if '--raw' in sys.argv else 1
print('%-34s'%'from '+' '.join('%5.2f'%(a+i*W) for i in range(n))); print('%-34s'%'whole thread, samples',' '.join('%5d'%tot[i] for i in range(n)))
for k,c in sorted(I.items(),key=lambda x:-sum(x[1].values()))[:26]: print('%-34s'%k[:34],' '.join('%5d'%c[i] for i in range(n)))
