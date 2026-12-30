"""12/27: does a switch change what stands still, or make it flicker? From still_run.py's recording. For each stop: the middle picture of each 2 s piece (median of its frames); places where one with the switch the
other way differs from BOTH its neighbours although those agree; and places that go there and back from one frame to the next. usage: still_look.py <tag> [recording's own stops as json]"""
import sys,json,subprocess,datetime,numpy as np
from concurrent.futures import ProcessPoolExecutor
O='@WORK@/victory-cache/'; tag=sys.argv[1]; J=json.load(open(O+f'logs/still-{tag}.json')); W,H=1280,720; V=O+f'shots/{tag}.mkv'
# (12/27: -ss counts from the recording's first picture, not from its clock's nought. Without this every piece was 48 s late.)
T0=float(subprocess.run(['ffprobe','-v','error','-show_entries','format=start_time','-of','csv=p=0',V],capture_output=True,text=True).stdout)
def frames(a,b,fps):
    a-=T0; b-=T0
    r=subprocess.run(['ffmpeg','-loglevel','error','-ss',f'{a:.3f}','-i',V,'-t',f'{b-a:.3f}','-vf',f'crop=iw:ih,scale={W}:{H}:flags=area,format=gray'+(f',fps={fps}' if fps else ''),'-fps_mode','passthrough','-f','rawvideo','-'],capture_output=True).stdout
    n=len(r)//(W*H); return np.frombuffer(r[:n*W*H],np.uint8).reshape(n,H,W)
def there(F):   # there and back within three pictures: how much of the picture, and the map
    n=np.zeros((H,W),np.float32); d=0
    for i in range(1,len(F)-1):
        a,b,c=F[i-1].astype(np.int16),F[i].astype(np.int16),F[i+1].astype(np.int16)
        if not (np.any(a!=b) and np.any(b!=c)): continue   # (the same picture recorded twice)
        x=np.minimum(abs(b-a),abs(b-c))-abs(c-a); s=np.sign(b-a)==np.sign(b-c); n+=(x>14)&s; d+=1
    return n/max(d,1)
def piece(j): a,b,v,what=j; F=frames(a,b,0); return what,v,a,np.median(F[::3],axis=0).astype(np.int16) if len(F) else None,there(F),len(F)
def flights():
    if 'flights' in J: return J['flights']
    D='@WORK@/GTA6/PrivateBuildV6/benchmarks/'+J['run']+'/'; E=[json.loads(l) for l in open(D+'scenario.jsonl',encoding='utf8') if l.strip()]; hz=E[0]['qpc_hz']
    import ctypes; q=ctypes.c_int64(); ctypes.windll.kernel32.QueryPerformanceCounter(ctypes.byref(q)); import time; now=time.time()
    return [now-(q.value-x['qpc_ticks'])/1e7-J['base'] for x in E if x['event']=='phase' and x['name']=='flight']
if __name__=='__main__':
    K=json.load(open(O+'logs/still-check.json')); T=J['turns']+[[J['turns'][-1][0]+2,None]]; jobs=[]
    for f,name in zip(flights(),('noon','night')):
        for (a,v),(b,_) in zip(T,T[1:]):
            lo,hi=a+.8,b-.05
            hold=next((i for i,(s,e) in enumerate(K['stops']) if f+s+1<=lo and hi<=f+e),None)
            if hold is not None: jobs.append((lo,hi,v,f'{name} stop {hold+1}'))
            elif f<lo and hi<f+K['length'] and not any(f+s-.2<hi and lo<f+e+.2 for s,e in K['stops']): jobs.append((lo,hi,v,f'{name} moving'))
    with ProcessPoolExecutor(12) as X: R=list(X.map(piece,jobs))
    M=np.ones((H,W),bool); M[:270,:150]=False   # (our panel)
    print(len(R),'pieces; pictures each:',sorted({r[5] for r in R})); tot={}
    for w in dict.fromkeys(r[0] for r in R):
        P=[r for r in R if r[0]==w and r[3] is not None]
        fl={v:100*np.mean([r[4][M].mean() for r in P if r[1]==v]) for v in dict.fromkeys(r[1] for r in P)}; line=f'{w:14} there and back, % of the picture a frame: '+', '.join(f'{"on" if v==J["on"] else "off"} {x:.4f}' for v,x in sorted(fl.items()))
        if 'stop' in w:
            for x,y,z in zip(P,P[1:],P[2:]):
                if x[1]==z[1]!=y[1]:
                    d=np.minimum(abs(y[3]-x[3]),abs(y[3]-z[3]))-abs(x[3]-z[3]); m=(d>10)&M; tot.setdefault('on' if y[1]==J['on'] else 'off',[]).append(m.sum())
                    line+=f' | {"on" if y[1]==J["on"] else "off"} against its neighbours: {m.sum()} places'
                    if m.sum()>60: from PIL import Image; q=np.stack([np.where(m,255,y[3]//2),y[3]//2,y[3]//2],-1).astype(np.uint8); Image.fromarray(np.hstack([q,np.repeat(y[3][...,None],3,2).astype(np.uint8),np.repeat(x[3][...,None],3,2).astype(np.uint8)])).save(O+f'shots/{tag}-{w.replace(" ","-")}-{"on" if y[1]==J["on"] else "off"}-{int(y[2])}.jpg')
        print(line)
    print('differs from both neighbours, places of',int(M.sum()),':',{k:(len(v),'pieces, median',float(np.median(v)),'most',int(max(v))) for k,v in tot.items()})
