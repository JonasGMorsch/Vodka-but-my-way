"""12/26: every translator profile and both wave sizes for the programs whose registers keep waves out, compiled with the installed driver. Costliest first; can be stopped and goes on where it was.
usage: sweep_regs.py <mini.pack> <census.json> <out dir> <hours> [least ms]"""
import sys,os,json,subprocess,hashlib,time,struct
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
mini,cen,O,hours=sys.argv[1],sys.argv[2],sys.argv[3],float(sys.argv[4]); least=float(sys.argv[5]) if len(sys.argv)>5 else .02; most=float(sys.argv[6]) if len(sys.argv)>6 else 99
os.makedirs(O+'/dx',exist_ok=True); MP='@WORK@/runners/vodka077v5/target-dev-build/release/make-pack.exe'; SH='@WORK@/runners/hustler/run/own/pack/from/created-shaders.bin'
W=set(x[:16] for x in os.listdir('@WORK@/runners/hustler/run/own/pack/v7/written') if x.endswith('.compute.dxil'))
A=[a for a in json.load(open(cen)) if a['h'] not in W and least<=a['ms']<most and a.get('waves',0)<16]
PR=['now','AggressiveSinkRemat','AggressiveRemat','BalancedSinkRemat','Balanced','Standard','NoHoistRemat','NoFixedRemat','AggressiveSinkRematWide','LoopOnlyDesc']
CH=O+'/list.choice'; open(CH,'w').write(''.join(a['h']+' 3\n' for a in A)); DB=O+'/done.json'; D=json.load(open(DB)) if os.path.exists(DB) else {}; V={}
for w in(64,32):
    for p in PR:
        tag=f'w{w}-{p}'; out=f'{O}/{tag}.pack'
        if not os.path.exists(out):
            e=dict(os.environ,RUST_LOG='warn'); e.pop('LARP_SHADER_PROFILES',None)
            if p!='now': e['LARP_SHADER_PROFILES']='*='+p
            r=subprocess.run([MP,'--card','rdna2','--threads',os.environ.get('AT','2'),'--wave',str(w),'--over',mini,'--choice',CH,'--without','depth_of_field,vignette',SH,out],capture_output=True,text=True,env=e)
            if not os.path.exists(out): print(tag,'FAILED',(r.stdout+r.stderr)[-400:],flush=True); continue
        f,R=regs.rows(out); V[tag]={k[0]:regs.code(f,row) for k,row in R.items() if k[1]==3}
print(len(A),'programs,',len(V),'forms made',flush=True); T0=time.time()
def one(j):
    h,m,b=j; k=h+m
    if k in D or time.time()-T0>hours*3600: return
    p=f'{O}/dx/{h}-{m}.dxil'; open(p,'wb').write(b); D[k]=regs.compile(p); os.path.exists(p+'.hlsl') and os.remove(p+'.hlsl')
# (all programs' forms at once, so that every thread has work)
J={}
for a in A:
    for tag,v in V.items():
        b=v.get(int(a['h'],16))
        if b: J[a['h'],hashlib.md5(b).hexdigest()[:12]]=b
print(len(J),'different forms',flush=True)
if int(os.environ.get('AT','2'))>4:
    with ThreadPoolExecutor(int(os.environ['AT'])) as x: list(x.map(one,[(h,m,b) for (h,m),b in J.items()]))
for a in A:
    h=a['h']; forms={}
    for tag,v in V.items():
        b=v.get(int(h,16))
        if b: forms.setdefault(hashlib.md5(b).hexdigest()[:12],[b,[]])[1].append(tag)
    with ThreadPoolExecutor(int(os.environ.get("AT","2"))) as x: list(x.map(one,[(h,m,b) for m,(b,_) in forms.items()]))
    json.dump(D,open(DB,'w')); res=sorted(((D[h+m],t) for m,(b,t) in forms.items() if 'v' in D.get(h+m,{})),key=lambda r:(-r[0]['threads'],r[0]['scr'],r[0]['v'],r[0]['isa']))
    print('%.3f ms %s now %s | console %s'%(a['ms'],h,(a.get('wave'),a.get('v'),a.get('threads')),a.get('con')and(*a['con'],regs.fit(a['con'][1],a['con'][0])[1])))
    for r,t in res[:3]: print('      w%d v%3d scr %d isa %6d threads %4d  %s'%(r['wave'],r['v'],r['scr'],r['isa'],r['threads'],' '.join(t[:4])),flush=True)
print('done',flush=True)
