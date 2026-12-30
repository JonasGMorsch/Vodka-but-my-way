"""12/29: the forms for the bench (LARP_PC_FORMS): every compute program the flights have timed, by all profiles of the translator and both wave sizes.
usage: make_forms.py <out dir> <least ms>      -> <out>/raw/<tag>/<hash>.compute.dxil and <out>/list.json"""
import sys,os,re,glob,json,subprocess,collections as C
from concurrent.futures import ThreadPoolExecutor
O=sys.argv[1]; least=float(sys.argv[2]); os.makedirs(O+'/raw',exist_ok=True); V='@WORK@/GTA6/PrivateBuildV8/'
MP=V+'cache/target-big/release/make-pack.exe'; SH=V+'cache/game/pipelines/created-shaders.bin'; BASE=V+'bin/direct/v7k.pack'
S=C.Counter(); F=0
for r in glob.glob(V+'cache/loop-fly/work/runs/20261229*'):
    for l in open(r+'/victory.log',encoding='utf8',errors='replace'):
        if "card's time per frame over" not in l: continue
        f=float(re.search(r'over (\d+) frames',l)[1]); F+=f
        for ms,h in re.findall(r'\| ([\d.]+) ms \([\d.]+x\) cs=([0-9a-f]{16})',l): S[h]+=f*float(ms)
hand={x[:16] for x in os.listdir(V+'bin/shader-replace') if '.compute.' in x}; L={h:v/F for h,v in S.items() if v/F>=least}; T={h:v for h,v in L.items() if h not in hand}
print(len(L),'programs named, %.2f ms; %d by the translator, %.2f ms'%(sum(L.values()),len(T),sum(T.values())),flush=True); json.dump(dict(ms=L,hand=sorted(hand&set(L))),open(O+'/list.json','w'))
CH=O+'/list.choice'; open(CH,'w').write(''.join(h+' 3\n' for h in T))
PR=['now','AggressiveSinkRemat','AggressiveRemat','BalancedSinkRemat','Balanced','Standard','NoHoistRemat','NoFixedRemat','AggressiveSinkRematWide','LoopOnlyDesc']
def make(j):
    w,p=j; out=f'{O}/raw/w{w}-{p}'
    if os.path.exists(out): return
    e={k:v for k,v in os.environ.items() if not k.startswith('LARP_')}; e.update(RUST_LOG='warn',LARP_AMD_FAST_FP='1',LARP_KILLS_GO_ON='all')
    if p!='now': e['LARP_SHADER_PROFILES']='*='+p
    r=subprocess.run([MP,'--card','rdna2','--threads','3','--wave',str(w),'--over',BASE,'--choice',CH,'--without','depth_of_field,vignette','--apart',out,SH,O+'/none.pack'],capture_output=True,text=True,env=e)
    print(out[-26:],len(os.listdir(out)) if os.path.exists(out) else (r.stdout+r.stderr)[-300:],flush=True)
with ThreadPoolExecutor(10) as x: list(x.map(make,[(w,p) for p in PR for w in(64,32)]))
