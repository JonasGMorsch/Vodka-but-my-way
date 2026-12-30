"""12/28: every translator profile, both wave sizes and some switches for programs that spill, by the installed driver. usage: spill_cure.py <out dir> <hash>..."""
import sys,os,json,subprocess,collections
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
O=sys.argv[1]; HS=sys.argv[2:]; os.makedirs(O+'/dx',exist_ok=True); MP=os.environ.get('MP','@WORK@/runners/vodka077v5/target-dev-build/release/make-pack.exe'); SH='@WORK@/runners/hustler/run/own/pack/from/created-shaders.bin'; BASE='@WORK@/GTA6/PrivateBuildV8/bin/direct/v7k.pack'
PR=['now','AggressiveSinkRemat','AggressiveRemat','BalancedSinkRemat','Balanced','Standard','NoHoistRemat','NoFixedRemat','AggressiveSinkRematWide','LoopOnlyDesc']; EX=[('',{}),('far',{'LARP_REMAKE_FAR':'1'}),('nocse',{'LARP_CSE_LOCAL':'0'}),('nofp',{'LARP_AMD_FAST_FP':'0'})]
CH=O+'/list.choice'; open(CH,'w').write(''.join(h+' 3\n' for h in HS)); V={}
def make(j):
    w,p,(n,e0)=j; tag=f'w{w}-{p}-{n}'; out=f'{O}/{tag}'
    if not os.path.exists(out):
        e={k:v for k,v in os.environ.items() if not k.startswith('LARP_')}; e.update(RUST_LOG='warn',LARP_AMD_FAST_FP='1',LARP_KILLS_GO_ON='all'); e.update(e0)
        if p!='now': e['LARP_SHADER_PROFILES']='*='+p
        r=subprocess.run([MP,'--card','rdna2','--threads','2','--wave',str(w),'--over',BASE,'--choice',CH,'--without','depth_of_field,vignette','--apart',out,SH,O+'/none.pack'],capture_output=True,text=True,env=e)
        if not os.path.exists(out): return tag,(r.stdout+r.stderr)[-300:]
    return tag,{h:open(f'{out}/{h}.compute.dxil','rb').read() for h in HS if os.path.exists(f'{out}/{h}.compute.dxil')}
with ThreadPoolExecutor(16) as x:
    for tag,v in x.map(make,[(w,p,e) for w in(64,32) for p in PR for e in EX]): V[tag]=v
bad=[t for t,v in V.items() if isinstance(v,str)]; print(len(V),'forms,',len(bad),'failed',V[bad[0]] if bad else ''); J={}
for t,v in V.items():
    if isinstance(v,dict):
        for h,b in v.items(): J.setdefault((h,b),[]).append(t)
print(len(J),'different programs'); L=list(J.items())
def one(i):
    (h,b),t=L[i]; p=f'{O}/dx/{h}-{i}.dxil'; open(p,'wb').write(b); r=regs.compile(p); return h,t,p,r
A=collections.defaultdict(list)
with ThreadPoolExecutor(24) as x:
    for h,t,p,r in x.map(one,range(len(L))): A[h].append((r.get('scr',9999) if 'v' in r else 9999,-r.get('waves',0),r.get('isa',0),t[0],len(t),p,r.get('v'),r.get('wave'),r.get('why','')))
json.dump(A,open(O+'/cure.json','w'))
for h in HS:
    c=regs.C.get(h+'.compute'); print(h,' '.join(regs.NAMES.get(h,['?']))[:60].strip(),'console',c); [print('    spills %4d, wave %s v %s, code %6d, %s (+%d alike) %s'%(q[0],q[7],q[6],q[2],q[3],q[4]-1,q[8][:80])) for q in sorted(A[h])[:4]]
