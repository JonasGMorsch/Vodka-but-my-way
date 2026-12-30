"""12/28: all switches of the translator, each alone, on programs that spill. usage: spill_switches.py <out dir> <hash,hash> [profile...]"""
import sys,os,re,subprocess,shutil
from concurrent.futures import ThreadPoolExecutor
O=sys.argv[1]; HS=sys.argv[2].split(','); PR=sys.argv[3:] or ['now']; os.makedirs(O,exist_ok=True); T='@WORK@/GTA6/PrivateBuildV8/prs/ports/crates/larp-shader/src'
N=set()
for d,_,F in os.walk(T):
    for f in F:
        if f.endswith('.rs'): N|=set(re.findall(r'"(LARP_[A-Z0-9_]+)"',open(os.path.join(d,f),encoding='utf-8',errors='replace').read()))
N={n for n in N if not re.search('AUDIT|CORPUS|TEST|DIGEST|SOURCES|RELEASE|DARK_EDGES|VIGNETTE|DEPTH_OF|HEAT_HAZE|WARP|ROAD|SHADER_PROFILES|_DIR',n)}; print(len(N),'switches')
CH=O+'/list.choice'; open(CH,'w').write(''.join(h+' 3\n' for h in HS)); MP='@WORK@/GTA6/PrivateBuildV8/cache/target-big/release/make-pack.exe'
def make(j):
    p,n,v=j; tag='w'+'-'.join((p,n,v)); out=O+'/'+tag; e={k:x for k,x in os.environ.items() if not k.startswith('LARP_')}; e.update(RUST_LOG='warn',LARP_AMD_FAST_FP='1',LARP_KILLS_GO_ON='all')
    if p!='now': e['LARP_SHADER_PROFILES']='*='+p
    if n: e[n]=v
    subprocess.run([MP,'--card','rdna2','--threads','2','--over','@WORK@/GTA6/PrivateBuildV8/bin/direct/v7k.pack','--choice',CH,'--without','depth_of_field,vignette','--apart',out,'@WORK@/runners/hustler/run/own/pack/from/created-shaders.bin',O+'/none.pack'],capture_output=True,env=e)
    return tag,out
J=[(p,'','') for p in PR]+[(p,n,v) for p in PR for n in sorted(N) for v in ('0','1','all')]
seen={}; 
with ThreadPoolExecutor(30) as x:
    for tag,out in x.map(make,J):
        try: k=b''.join(open(f'{out}/{h}.compute.dxil','rb').read() for h in HS)
        except OSError: shutil.rmtree(out,ignore_errors=True); continue
        if k in seen: shutil.rmtree(out); seen[k].append(tag)
        else: seen[k]=[tag]
print(len(J),'settings,',len(seen),'different'); open(O+'/alike.txt','w').write('\n'.join(' = '.join(v) for v in seen.values()))
