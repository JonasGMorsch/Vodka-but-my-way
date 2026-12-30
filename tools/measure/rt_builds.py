"""Ray-tracing structures built, by kind and size (12/26), from LARP_RT_BUILD_LOG=400000. usage: rt_builds.py <victory.log> <fps> [last seconds=40]"""
import sys,re,collections as C,datetime as D
fps=float(sys.argv[2]); keep=float(sys.argv[3]) if len(sys.argv)>3 else 40; R=[]
for l in open(sys.argv[1],encoding='utf-8',errors='replace'):
    m=re.search(r'\b(top|bottom) flags=0x([0-9a-f]+) descs=(\d+) dest=0x([0-9a-f]+)\+0x([0-9a-f]+)',l)
    if not m: continue
    t=re.match(r'\D*(\d+)-(\d+)-(\d+)T(\d+):(\d+):([\d.]+)',l); s=int(t[4])*3600+int(t[5])*60+float(t[6])
    n=int(m[3]) if m[1]=='top' else sum(int(x) or int(v) for v,x in re.findall(r'vertices=(\d+).*?indices=(\d+)',l))//3
    R.append((s,m[1],int(m[2],16),n,int(m[4],16),int(m[5],16)))
e=R[-1][0]; R=[r for r in R if r[0]>e-keep]; F=keep*fps; print(len(R),'builds,',round(len(R)/F,1),'a frame')
G=C.defaultdict(lambda:[0,0,C.Counter(),[]])
for s,k,f,n,d,z in R: g=G[k,f]; g[0]+=1; g[1]+=n; g[2][d]+=1; g[3].append(n)
for (k,f),(c,n,d,v) in sorted(G.items(),key=lambda x:-x[1][1]):
    v.sort(); fl=[w for b,w in ((1,'may update'),(2,'may compact'),(4,'fast trace'),(8,'fast build'),(16,'least memory'),(32,'UPDATE')) if f&b]
    print('%-6s %-34s %6.1f a frame, %8.0f %s a frame, median %d, largest %d, places %d'%(k,'+'.join(fl) or 'plain',c/F,n/F,'instances' if k=='top' else 'triangles',v[len(v)//2],v[-1],len(d)))
    for (a,q) in d.most_common(3): print('          the same place %.2f a frame'%(q/F))
