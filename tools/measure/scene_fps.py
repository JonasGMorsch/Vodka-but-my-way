"""fps by scene in flights over the same route with different tools (12/30): scenes are parted where the camera jumps. usage: py -3.11 -I scene_fps.py <ticks file> <run folder> <ticks file> <run folder>"""
import sys,json,os
exec(open('@WORK@/victory-cache/scripts/camera_read.py',encoding='utf-8').read().split("for f in sys.argv")[0])
def lap(f,d):
    if os.path.exists(d+'/scenario.jsonl'):
        e=[json.loads(x) for x in open(d+'/scenario.jsonl') if x.strip()]; a=next(x['qpc_ticks'] for x in e if x['event']=='phase' and x['name']=='flight')/1e4; b=next(x['qpc_ticks'] for x in e if x['event']=='finish')/1e4
    else: p=json.load(open(d+'/run.json'))['passes'][0]; a,b=p['capture_start_qpc_ns']/1e6,p['capture_end_qpc_ns']/1e6
    C=[c for c in read(f)[1] if a<=c[0]<=b]; S=[[C[0]]]
    for x,y in zip(C,C[1:]):
        if math.dist(x[1:4],y[1:4])>30: S.append([])
        S[-1].append(y)
    return a,[s for s in S if len(s)>40]
(a0,A),(b0,B)=lap(*sys.argv[1:3]),lap(*sys.argv[3:5]); print(len(A),len(B),'scenes')
def fps(s,part=1.0):     # the last 60% of a scene: what comes right after a jump is loading
    s=s[int(len(s)*.4):]; return 1000*(len(s)-1)/(s[-1][0]-s[0][0])
R=[]
for i,x in enumerate(A):
    y=min(B,key=lambda y:math.dist(y[-1][1:4],x[-1][1:4]))
    if math.dist(y[-1][1:4],x[-1][1:4])>15: continue
    R.append((fps(x),fps(y),(y[0][0]-b0)/1000)); print('scene %d: old tool %.1f, new tool %.1f fps (%+.1f%%), begins %.0f s into the new lap'%(i+1,R[-1][0],R[-1][1],100*(R[-1][1]/R[-1][0]-1),R[-1][2]))
