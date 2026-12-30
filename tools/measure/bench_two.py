"""12/29: round two: the winners of bench_read.py all at once against the pack, by turns (turn 0 the pack's, turn 1 the winners).
usage: bench_two.py make <bench dir> <new dir>   |   bench_two.py read <new dir> <run>..."""
import sys,os,re,json,shutil,statistics as S,collections as C
if sys.argv[1]=='make':
    B,N=sys.argv[2:4]; J=json.load(open(B+'/best.json')); shutil.rmtree(N,ignore_errors=True); os.makedirs(N); K={}
    for h,r in J.items():
        if r['gain']+3*r['err']<0 and -r['gain']*r['ms']>=.001: shutil.copyfile(f"{B}/{r['file']}.dxil",f'{N}/{h}.1.dxil'); K[h]=r
    json.dump(K,open(N+'/index.json','w')); print(len(K),'programs, promised %.3f ms'%sum(r['gain']*r['ms'] for r in K.values()))
else:
    K=json.load(open(sys.argv[2]+'/index.json')); W={0:[],1:[]}; P={0:C.defaultdict(list),1:C.defaultdict(list)}; pairs=[]
    for run in sys.argv[3:]:
        T=[]; last=None; made=0
        for l in open(run+'/victory.log',encoding='utf8',errors='replace'):
            if "card's time per frame over" in l: last=(float(re.search(r'worked ([\d.]+) ms',l)[1]),{h:float(ms) for ms,h in re.findall(r'\| ([\d.]+) ms \([\d.]+x\) cs=([0-9a-f]{16})',l)})
            m=re.search(r'times above are of turn (\d+) of \d+; (\d+) forms',l)
            if m and last:
                if last[0]>=15 and int(m[2])==made: T.append((int(m[1]),*last))
                made=int(m[2]); last=None
        for a,b,c in zip(T,T[1:],T[2:]):
            if a[0]==c[0]!=b[0]:
                sign=1 if b[0]==1 else -1; pairs.append(sign*(b[1]-(a[1]+c[1])/2))
                for h in K:
                    if all(h in x[2] for x in(a,b,c)): P[0][h].append(sign*(b[2][h]-(a[2][h]+c[2][h])/2))
        print(run[-26:],len(T),'turns')
    n=len(pairs); print('all winners at once: the card works %+.3f ms a frame (+-%.3f, %d pairs, median %+.3f)'%(S.mean(pairs),S.stdev(pairs)/n**.5,n,S.median(pairs)))
    R=sorted(((S.median(v),h,S.stdev(v)/len(v)**.5) for h,v in P[0].items() if len(v)>5)); print('sum by program %+.3f ms; promised %+.3f'%(sum(r[0] for r in R),sum(K[r[1]]['gain']*K[r[1]]['ms'] for r in R)))
    keep=[h for m,h,e in R if m+2*e<0]; print(len(keep),'hold up, %.3f ms; %d are slower'%(sum(m for m,h,e in R if h in keep),sum(m-2*e>0 for m,h,e in R)))
    for m,h,e in R[:25]: print('  %s %+.4f +-%.4f (promised %+.4f) %s'%(h,m,e,K[h]['gain']*K[h]['ms'],K[h]['tags'][0]))
    json.dump(keep,open(sys.argv[2]+'/keep.json','w'))
