"""12/29: Microsoft's optimizer over all programs of make_forms.py's list, as the pack has them. usage: opt_all.py <forms dir> <out dir>"""
import sys,os,json; sys.path.insert(0,'@WORK@/victory-cache/scripts')
import opt_sweep as S
def one(j):
    h,tag,src,O=j; import dxopt
    try: _,t=dxopt.run(open(src,'rb').read(),S.SETS[tag].split()+['-strip-dead-prototypes','-S']); t=t[t.index('target datalayout'):]; b=S.sealed(dxopt,t); open(f'{O}/{h}.{tag}.dxil','wb').write(b); return None
    except (Exception,SystemExit) as e: return h+' '+tag+' '+str(e)[:150]
if __name__=='__main__':
    from multiprocessing import Pool; F,O=sys.argv[1:3]; os.makedirs(O,exist_ok=True); L=json.load(open(F+'/list.json')); f,R=S.regs.rows(S.PACK); J=[]
    for h in L['ms']:
        w=S.W+h+'.compute.dxil'; k=(int(h,16),3,0)
        if not(os.path.exists(w) or k in R): continue
        src=f'{O}/{h}.pack.dxil'; open(src,'wb').write(open(w,'rb').read() if os.path.exists(w) else S.regs.code(f,R[k])); J+=[(h,t,src,O) for t in S.SETS]
    with Pool(30) as x: bad=[r for r in x.imap_unordered(one,J,4) if r]
    print(len(J),'forms asked for,',len(bad),'refused',bad[:4])
