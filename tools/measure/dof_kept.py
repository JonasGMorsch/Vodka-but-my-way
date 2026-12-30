"""12/29: the programs of the pack that leave depth of field (and the vignette) out, as the game has them. usage: dof_kept.py <out dir>
<out>/kept/<hash>.<stage>.dxil: only those that differ from the form without."""
import sys,os,re,glob,subprocess,filecmp,shutil
from concurrent.futures import ThreadPoolExecutor
O=sys.argv[1]; V='@WORK@/GTA6/PrivateBuildV8/'; os.makedirs(O,exist_ok=True)
MP=V+'cache/target-big/release/make-pack.exe'; SH=V+'cache/game/pipelines/created-shaders.bin'; BASE=V+'bin/direct/v8o.pack'
L=[l for l in open('@WORK@/victory-cache/shader-names.txt',encoding='utf8',errors='replace')]
print('names file:',L[0].strip()[:150]); W=re.compile(r'CoC|DOF|DepthOfField|Composite|TileDownsample|Downsample8x8')
H={}
for l in L:
    m=re.search(r'\b[0-9a-f]{16}\b',l)
    if m and W.search(l): H[m[0]]=l.strip()
print(len(H),'programs by name'); CH=O+'/list.choice'; open(CH,'w').write(''.join(f'{h} {s}\n' for h in H for s in (0,1,2,3)))
def make(j):
    n,w=j; e={k:v for k,v in os.environ.items() if not k.startswith('LARP_')}; e.update(RUST_LOG='warn',LARP_AMD_FAST_FP='1',LARP_KILLS_GO_ON='all')
    a=[MP,'--card','rdna2','--threads','12','--over',BASE,'--choice',CH]+(['--without',w] if w else [])+['--apart',f'{O}/{n}',SH,f'{O}/{n}.none']
    r=subprocess.run(a,capture_output=True,text=True,env=e); print(n,len(os.listdir(f'{O}/{n}')) if os.path.isdir(f'{O}/{n}') else (r.stdout+r.stderr)[-500:],flush=True)
with ThreadPoolExecutor(3) as x: list(x.map(make,[('without','depth_of_field,vignette'),('vig','vignette'),('kept','')]))
os.makedirs(O+'/diff',exist_ok=True); n=0
for f in sorted(os.listdir(O+'/vig')):
    if not f.endswith('.dxil'): continue
    a,b=f'{O}/without/{f}',f'{O}/vig/{f}'
    if os.path.exists(a) and not filecmp.cmp(a,b,False):
        n+=1; print(f,H.get(f[:16],'')[:110])
        for g in glob.glob(f'{O}/vig/{f[:-5]}*'): shutil.copy(g,O+'/diff')
print(n,'differ')
