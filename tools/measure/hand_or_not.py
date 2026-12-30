"""12/26: V7's hand-written compute and pixel programs against the plain translation: registers and lanes. hand_or_not.py <pack with them> <pack without> <timed log> <out dir>"""
import sys,os; sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
from concurrent.futures import ThreadPoolExecutor
A,B,log,O=sys.argv[1:5]; os.makedirs(O,exist_ok=True); T=regs.times(log)
W=sorted({x[:16] for x in os.listdir('@WORK@/runners/hustler/run/own/pack/v7/written') if x.endswith('.compute.dxil')})
fa,ra=regs.rows(A); fb,rb=regs.rows(B); J=[]
for h in W:
    k=(int(h,16),3,0); k=k if k in ra else next((x for x in ra if x[0]==k[0] and x[1]==3),None)
    if not k or k not in rb: print(h,'not in both'); continue
    a,b=regs.code(fa,ra[k]),regs.code(fb,rb[k])
    if a==b: print(h,'the same in both (%.3f ms)'%T.get(h,0)); continue
    for t,c in(('hand',a),('plain',b)): open(f'{O}/{h}.{t}.dxil','wb').write(c)
    J.append(h)
def one(h): return h,regs.compile(f'{O}/{h}.hand.dxil'),regs.compile(f'{O}/{h}.plain.dxil')
with ThreadPoolExecutor(int(os.environ.get('AT','4'))) as x: Z=list(x.map(one,J))
s=lambda r:'w%d v%3d scr %d isa %6d %4d lanes'%(r['wave'],r['v'],r['scr'],r['isa'],r['threads']) if r.get('wave') else str(r)[:60]
for h,a,b in sorted(Z,key=lambda z:-T.get(z[0],0)):
    m='' if not(a.get('wave') and b.get('wave')) else 'PLAIN MORE' if b['threads']>a['threads'] else 'hand more' if a['threads']>b['threads'] else ''
    print('%6.3f ms %s hand %s | plain %s | %s %s'%(T.get(h,0),h,s(a),s(b),m,regs.NAMES.get(h,['','?'])[-1].strip()[:46]))
