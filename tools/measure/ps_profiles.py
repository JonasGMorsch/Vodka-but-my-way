"""12/26: pixel programs by every translator profile, registers with a made-up partner. ps_profiles.py <mini.pack> <out dir> <hash>..."""
import sys,os,subprocess,hashlib
A=sys.argv[:]; mini,O=A[1:3]; H=A[3:]; os.makedirs(O+'/dx',exist_ok=True); sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
sys.argv=['ps_pack.py',mini,'@WORK@/GTA6/PrivateBuildV6/benchmarks/20261226T164728Z-a0ffaa9b/victory.log',O,'0']; exec(open('@WORK@/victory-cache/scripts/ps_pack.py').read().split("if __name__=='__main__':\n    best")[0])
MP='@WORK@/runners/vodka077v5/target-dev-build/release/make-pack.exe'; SH='@WORK@/runners/hustler/run/own/pack/from/created-shaders.bin'
CH=O+'/list.choice'; open(CH,'w').write(''.join(h+' 2\n' for h in H)); Z={}
for p in ['now','AggressiveSinkRemat','AggressiveRemat','BalancedSinkRemat','Balanced','Standard','NoHoistRemat','NoFixedRemat','AggressiveSinkRematWide','LoopOnlyDesc']:
    out=f'{O}/{p}.pack'; e=dict(os.environ,RUST_LOG='warn'); e.pop('LARP_SHADER_PROFILES',None)
    if p!='now': e['LARP_SHADER_PROFILES']='*='+p
    if not os.path.exists(out):
        r=subprocess.run([MP,'--card','rdna2','--threads','2','--over',mini,'--choice',CH,'--without','depth_of_field,vignette',SH,out],capture_output=True,text=True,env=e)
        if not os.path.exists(out): print(p,'FAILED',(r.stdout+r.stderr)[-300:]); continue
    f,R=regs.rows(out)
    for h in H:
        for k in R:
            if k[0]==int(h,16) and k[1]==2: b=regs.code(f,R[k]); Z.setdefault(h,{}).setdefault(hashlib.md5(b).hexdigest()[:8],[b,[]])[1].append(p)
for h in H:
    rs=[]
    for m,(b,ps) in Z.get(h,{}).items():
        d=f'{O}/dx/{h}.pixel.dxil'; open(d,'wb').write(b); r=measure(h,d,'.'+m) if False else None
        q=f'{O}/dx/{h}.{m}.dxil'; open(q,'wb').write(b); r=measure(h,q,'.'+m); rs.append((r.get('v',999),r.get('isa',0),ps,r.get('why','')))
    print(h,'console',C.get(h+'.pixel'),flush=True)
    for v,i,ps,w in sorted(rs): print('    v%d = %d lanes, code %d  %s %s'%(v,min(16,512//max(8,(v+7)//8*8))*64,i,' '.join(ps),w[:80]),flush=True)
