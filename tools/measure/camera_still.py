"""Where the camera of a flight stands still (12/30): only within the measured laps. usage: py -3.11 -I camera_still.py <ticks file> <run folder>   Both tools: 0.7 (scenario.jsonl), 1.0 (run.json)."""
import sys,json,os
exec(open('@WORK@/victory-cache/scripts/camera_read.py',encoding='utf-8').read().split("for f in sys.argv")[0])
from collections import Counter
f,d=sys.argv[1:3]; B=[]
if os.path.exists(d+'/scenario.jsonl'):
    a=None
    for e in map(json.loads,filter(str.strip,open(d+'/scenario.jsonl'))):
        if e['event']=='phase' and e['name']=='flight': a=e['qpc_ticks']/1e4
        elif e['event']=='finish' and a: B.append((a,e['qpc_ticks']/1e4)); a=None
else: B=[(p['capture_start_qpc_ns']/1e6,p['capture_end_qpc_ns']/1e6) for p in json.load(open(d+'/run.json'))['passes'] if p.get('capture_start_qpc_ns')]
T,C,G=read(f)
for a,b in B:
    c=[x for x in C if a<=x[0]<=b]; R=[(y[0]-x[0],math.dist(x[1:4],y[1:4]),turn(x,y)) for x,y in zip(c,c[1:])]
    still=[r[1]<1e-4 and r[2]<2e-3 for r in R]; H=[]; k=0; t=0
    for i,s in enumerate(still+[False]):
        if s: k+=1; t+=R[i][0]
        elif k: H.append((k,t,i)); k=0; t=0
    near=lambda i,k: any(R[j][1]>3 for j in range(max(0,i-k-6),min(len(R),i+3)))     # (a jump to the next scene is beside it)
    away=[h for h in H if not near(h[2],h[0])]
    print('%s: lap of %.1f s, %d cameras | standing: %d frames in %d holds, %.1f s | beside a jump: %d frames | in the middle of a movement: %d frames in %d holds, lengths %s'%(os.path.basename(f),(b-a)/1000,len(c),sum(still),len(H),sum(h[1] for h in H)/1000,sum(h[0] for h in H)-sum(h[0] for h in away),sum(h[0] for h in away),len(away),dict(sorted(Counter(h[0] for h in away).items()))))
    # step against frame time, where it moves and no jump is near
    E=[]
    for i in range(20,len(R)-20):
        w=[R[j][1]/R[j][0] for j in range(i-15,i+16) if not still[j] and R[j][1]<3]
        if len(w)>15 and not still[i] and R[i][1]<3 and S.median(w)>1e-4: E.append(abs(R[i][1]/R[i][0]/S.median(w)-1)*100)
    if E: print('   moving frames: step against its own frame time off by %.1f%% in the middle, one in ten over %.0f%%, over a quarter off %.1f%%'%(q(E,.5),q(E,.9),100*sum(e>25 for e in E)/len(E)))
