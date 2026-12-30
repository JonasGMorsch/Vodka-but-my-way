"""Average, 1% and 0.1% lows of real frames (two presents each) and the longest frames, per drive (12/25). usage: lows.py <tag>   first drive left out; from 28 s on"""
import csv,glob,re,sys,collections as C
G=C.defaultdict(list)
for p in sorted(glob.glob('@WORK@/GTA6/PrivateBuildV6/logs/pm-%s-*.csv'%sys.argv[1]),key=lambda p:int(re.search(r'-(\d+)-\w+\.csv',p)[1])):
    n,k=re.search(r'-(\d+)-(\w+)\.csv',p).groups()
    if n=='1': continue
    R=[r for r in csv.DictReader(open(p,encoding='utf-8-sig')) if r['MsBetweenPresents']!='NA']; t0=float(R[0]['TimeInQPC'])/1e7
    X=[(float(r['MsBetweenPresents']),float(r['TimeInQPC'])/1e7-t0) for r in R]; x=[a for a,t in X if t>28]
    if not x: continue
    G[k].append((sorted((a+b for a,b in zip(x[0::2],x[1::2])),reverse=True),[(round(a),round(t,1)) for a,t in sorted((y for y in X if y[1]>28),reverse=True)[:2]]))
low=lambda f,q:1000*max(1,int(len(f)*q))/sum(f[:max(1,int(len(f)*q))])
for k,L in G.items(): print('%-5s avg %s  1%% %s  0.1%% %s  longest %s'%(k,*[' '.join('%.1f'%y for y in z) for z in([1000*len(f)/sum(f) for f,_ in L],[low(f,.01) for f,_ in L],[low(f,.001) for f,_ in L])],[m[0] for _,m in L]))
