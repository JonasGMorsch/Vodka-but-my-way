"""12/29: Microsoft's optimizer over the dearest compute programs of the pack: does the validator take it, and what does the driver's compiler make of it.
usage: opt_sweep.py <out dir> <n> [run folders for the ranking]"""
import sys,os,re,json,glob,collections as C,subprocess
sys.path.insert(0,'@WORK@/victory-cache/scripts')
SETS={'comb':'-simplifycfg -instcombine -early-cse -adce -simplifycfg','gvn':'-simplifycfg -early-cse -gvn -sccp -bdce -instcombine -adce -simplifycfg','gvnonly':'-gvn -adce','loop':'-loop-simplify -lcssa -licm -indvars -instcombine -gvn -adce -simplifycfg',
'reas':'-reassociate -early-cse -gvn -instcombine -adce -simplifycfg','hoist':'-dxil-gvn-hoist -simplifycfg -early-cse -adce','jump':'-jump-threading -correlated-propagation -simplifycfg -gvn -instcombine -adce -simplifycfg'}
W='@WORK@/GTA6/PrivateBuildV8/bin/direct/wide-nospill/'; PACK='@WORK@/GTA6/PrivateBuildV8/bin/direct/v7k.pack'
import importlib.util as IU
def own():
    s=IU.spec_from_file_location('regs_own','@WORK@/victory-cache/scripts/regs.py'); m=IU.module_from_spec(s); s.loader.exec_module(m); return m
regs=own()
def sealed(dxopt,t):
    """Assembled and signed; what the program says it needs is put right where the passes took something away."""
    for _ in range(3):
        try: return dxopt.A.sign(dxopt.A.assemble(t))
        except SystemExit as e:
            m=re.search(r'Flags declared=(\d+), actual=(\d+)',str(e))
            if not m or f'i64 {m[1]}' not in t: raise
            t=t.replace(f'i64 {m[1]}',f'i64 {m[2]}')
    raise SystemExit('flags')
def work(j):
    h,tag,src,O=j; import dxopt; p=f'{O}/{h}.{tag}.dxil'
    try:
        if tag!='was':
            _,t=dxopt.run(open(src,'rb').read(),SETS[tag].split()+['-strip-dead-prototypes','-S']); t=t[t.index('target datalayout'):]; b=sealed(dxopt,t); open(p,'wb').write(b)
        else: p=src
        r=regs.compile(p); [os.remove(p+x) for x in('.hlsl','.rs') if os.path.exists(p+x)]; return h,tag,{k:r.get(k) for k in('v','s','scr','wave','waves','isa','why')}
    except (Exception,SystemExit) as e: return h,tag,dict(why=str(e)[:160])
if __name__=='__main__':
    from multiprocessing import Pool
    O=sys.argv[1]; os.makedirs(O,exist_ok=True); n=int(sys.argv[2]); S=C.Counter(); F=0
    for r in sys.argv[3:] or glob.glob('@WORK@/GTA6/PrivateBuildV8/cache/loop-fly/work/runs/20261229*'):
        for l in open(r+'/victory.log',encoding='utf8',errors='replace'):
            if "card's time per frame over" not in l: continue
            f=float(re.search(r'over (\d+) frames',l)[1]); F+=f
            for ms,h in re.findall(r'\| ([\d.]+) ms \([\d.]+x\) cs=([0-9a-f]{16})',l): S[h]+=f*float(ms)
    f,R=regs.rows(PACK); J=[]; ms={}
    for h,v in S.most_common(n):
        src=f'{O}/{h}.pack.dxil'; w=W+h+'.compute.dxil'; k=(int(h,16),3,0)
        if os.path.exists(w): b=open(w,'rb').read()
        elif k in R: b=regs.code(f,R[k])
        else: continue
        open(src,'wb').write(b); ms[h]=v/F; J+=[(h,t,src,O) for t in ['was',*SETS]]
    D=C.defaultdict(dict)
    with Pool(int(os.environ.get('N','30'))) as x:
        for h,t,r in x.imap_unordered(work,J): D[h][t]=r
    json.dump(dict(ms=ms,D=D),open(O+'/sweep.json','w')); bad=C.Counter((r['why'] or '')[:90] for v in D.values() for r in v.values() if r.get('why')); print(len(D),'programs',sum(ms.values()),'ms;',bad.most_common(5))
    for t in SETS:
        ok=[h for h in D if D[h][t].get('isa') and D[h]['was'].get('isa')]; print('%-8s taken %3d; code %+.1f%% weighted by time, fewer waves in %d, more in %d, new spills %d'%(t,len(ok),100*(sum(ms[h]*D[h][t]['isa']/D[h]['was']['isa'] for h in ok)/max(1e-9,sum(ms[h] for h in ok))-1),sum(D[h][t]['waves']*D[h][t]['wave']<D[h]['was']['waves']*D[h]['was']['wave'] for h in ok),sum(D[h][t]['waves']*D[h][t]['wave']>D[h]['was']['waves']*D[h]['was']['wave'] for h in ok),sum((D[h][t]['scr'] or 0)>(D[h]['was']['scr'] or 0) for h in ok)))
