"""12/28: registers and spills of EVERY compute program of a pack, the largest first, with the installed driver's compiler (no work on the card).
usage: spill_all.py <pack> <out dir> [threads]   Goes on where it stopped: one JSON line a program in <out dir>/all.jsonl."""
import sys,os,json,threading
sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
from concurrent.futures import ThreadPoolExecutor
import subprocess as _s
if 'larp-134' in _s.run(['tasklist'],capture_output=True,text=True).stdout: sys.exit('a game is open: this opens the graphics driver and freezes it (12/28)')
pack,O=sys.argv[1:3]; N=int(sys.argv[3]) if len(sys.argv)>3 else 2; os.makedirs(O,exist_ok=True); J=O+'/all.jsonl'
done={json.loads(l)['h'] for l in open(J)} if os.path.exists(J) else set(); f,R=regs.rows(pack); L=threading.Lock()
todo=sorted(((v[1],k) for k,v in R.items() if k[1]==3),reverse=True); todo=[k for _,k in todo if '%016x'%k[0] not in done]; import re; FIRST=re.compile('GatherRaymarched|LocalLights|ActivateRays|IrradianceCache|[Tt]race|RayQuery|Gather_Classified'); todo.sort(key=lambda k: not FIRST.search(' '.join(regs.NAMES.get('%016x'%k[0],[''])))); print(len(done),'done,',len(todo),'to do',flush=True); out=open(J,'a')
def one(k):
    h='%016x'%k[0]; p=O+'/'+h+'.compute.dxil'
    with L: b=regs.code(f,R[k])
    open(p,'wb').write(b)
    try: r=regs.compile(p)
    except Exception as e: r=dict(why='error '+str(e)[:120])
    for x in ('','.rs','.hlsl','.bin'):
        if os.path.exists(p+x): os.remove(p+x)
    with L: out.write(json.dumps(dict(h=h,bytes=len(b),**r))+'\n'); out.flush()
with ThreadPoolExecutor(N) as x: list(x.map(one,todo))
print('all done')
