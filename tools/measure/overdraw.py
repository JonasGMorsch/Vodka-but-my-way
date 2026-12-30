"""12/27: pixels of the geometry pass (five targets or more, with depth) in a written-down frame: how often the picture is covered, and by which programs. usage: overdraw.py <list.txt> [width=1920 height=1088]"""
import re,sys,collections as C
W,H=(int(sys.argv[2]),int(sys.argv[3])) if len(sys.argv)>3 else (1920,1088)
P=C.defaultdict(lambda:[0,0,0]); T=[0,0]; small=C.Counter(); eg=None; dep=C.Counter()
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    m=re.search(r' TO \[([^\]]*)\]',l)
    if not m or m[1].count(':Target')<5 or ':Depth' not in m[1]: continue
    q=re.search(r'pixels (\d+)',l); px=int(q[1]) if q else 0; eg=eg or l
    ps=(re.search(r' ps=(\w+)',l) or [0,'none'])[1]; x=P[ps]; x[0]+=1; x[1]+=px; x[2]+=px==0; T[0]+=1; T[1]+=px
    dep['reads depth only' if ':DepthRead' in m[1] else 'writes depth']+=px
print('%d draws, %d pixels = the picture %.2f times; %d draws without a pixel'%(T[0],T[1],T[1]/W/H,sum(x[2] for x in P.values()))); print(dict(dep))
for ps,x in sorted(P.items(),key=lambda x:-x[1][1])[:10]: print('  %s: %4d draws, %.2f of the picture, %d without a pixel'%(ps,x[0],x[1]/W/H,x[2]))
print(eg[:700])
