"""12/26: a small pack with only the compute programs of a list, to try translator settings in seconds. usage: minipack.py <pack> <census.json> <out.pack> [least ms]"""
import sys,json,struct,os,shutil
sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
pack,cen,out=sys.argv[1:4]; least=float(sys.argv[4]) if len(sys.argv)>4 else 0
f,R=regs.rows(pack); hs={int(a['h'],16) for a in json.load(open(cen)) if a['ms']>=least}
f.seek(16); n=len(R); t=f.read(56*n); keep=[t[56*i:56*i+56] for i in range(n) if t[56*i+8]==int(os.environ.get('STAGE','3')) and struct.unpack_from('<Q',t,56*i)[0] in hs]
at=16+56*len(keep); body=b''; rows=[]
for r in keep:
    pad=(-(at+len(body)))%16; body+=b'\0'*pad; size=struct.unpack_from('<I',r,12)[0]+struct.unpack_from('<I',r,48)[0]; f.seek(struct.unpack_from('<Q',r,16)[0]); rows.append(r[:16]+struct.pack('<Q',at+len(body))+r[24:]); body+=f.read(size)
open(out,'wb').write(b'HUSTLER2'+struct.pack('<I',len(keep))+b'\0'*4+b''.join(rows)+body)
p=out.replace('.pack','.pipelines'); 
if not os.path.exists(p): os.link(pack.replace('.pack','.pipelines'),p)
open(out.replace('.pack','.choice'),'w').write(''.join(f'{h:016x} 3\n' for h in sorted(hs))); print(len(keep),'programs',os.path.getsize(out)>>20,'MB')
