"""12/26: registers of some programs out of a pack, against the census. some_regs.py <pack> <census.json> <out dir> <hash start>..."""
import sys,os,json; sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
P,cen,O=sys.argv[1:4]; os.makedirs(O,exist_ok=True); f,R=regs.rows(P); A={a['h']:a for a in json.load(open(cen))}
for w in sys.argv[4:]:
    for k,row in R.items():
        h='%016x'%k[0]
        if k[1]==3 and h.startswith(w):
            p=f'{O}/{h}.dxil'; open(p,'wb').write(regs.code(f,row)); r=regs.compile(p,keep=True); a=A.get(h,{}); print('%.3f %s was w%s v%s threads %s -> w%s v%s scr %s threads %s code %s %s'%(a.get('ms',0),h,a.get('wave'),a.get('v'),a.get('threads'),r.get('wave'),r.get('v'),r.get('scr'),r.get('threads'),r.get('isa'),r.get('why','')),flush=True)
