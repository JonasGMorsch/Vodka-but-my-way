"""12/29: what AMD's compiler makes of mesh programs in two folders (make-pack --apart): group memory, registers, code. usage: mesh_count.py <old> <new> <out> [n]"""
import sys,os,re,csv,subprocess,glob,collections as C
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
RGA='@WORK@/tools/rga/rga.exe'; A,B,O=sys.argv[1:4]; n=int(sys.argv[4]) if len(sys.argv)>4 else 999; os.makedirs(O,exist_ok=True); GP='@WORK@/victory-cache/rga/mesh.gpso'
def one(j):
    side,d,x=j; h=x[:16]; p=f'{O}/{h}.{side}.dxil'; open(p,'wb').write(open(f'{d}/{x}','rb').read())
    try: regs.rootsig(p,p)
    except Exception as e: return side,h,dict(why='rs '+str(e)[:80])
    t=f'{O}/{h}_{side}'
    r=subprocess.run([RGA,'-s','dx12','-c','gfx1030','--rs-bin',p+'.rs','--gpso',GP,'--ms-blob',p,'--ps-blob','@HOME@/AppData/Local/Temp/claude/s/282039975234/scratchpad/t.dxil','-a',t+'.txt','--isa',t+'.isa'],capture_output=True,text=True,errors='replace',timeout=200)
    f=[y for y in glob.glob(O+'/*') if f'{h}_{side}' in y and y.endswith('.txt')]
    if not f: return side,h,dict(why=(r.stdout+r.stderr)[-300:])
    l=open(f[0],encoding='utf8',errors='replace').read().splitlines(); return side,h,dict(zip(l[0].split(','),l[1].split(',')))
f=[x for x in sorted(os.listdir(B)) if x.endswith('.dxil')]; f=f[::max(1,len(f)//n)][:n]
with ThreadPoolExecutor(30) as x: R=list(x.map(one,[(s,d,y) for y in f for s,d in(('old',A),('new',B))]))
T=C.defaultdict(dict); [T[h].__setitem__(s,r) for s,h,r in R]; bad=[r['why'] for _,_,r in R if r.get('why')]; print(len(T),'programs;',len(bad),'failed',bad[:1]); ks=[k for k in next((r for _,_,r in R if not r.get('why')),{})]; print(ks)
for k in ks:
    try: v=[(float(t['old'][k]),float(t['new'][k])) for t in T.values() if 'why' not in t['old'] and 'why' not in t['new']]
    except ValueError: continue
    if v: print('%-22s old %.0f new %.0f  (sum; less in %d, more in %d of %d)'%(k,sum(a for a,b in v),sum(b for a,b in v),sum(b<a for a,b in v),sum(b>a for a,b in v),len(v)))
