"""Names addresses of an exe whose PDB is gone, by finding the same code in a build that has one. (12/23)
usage: py -3.11 -I same_code.py <old exe> <new exe with pdb beside it> <rva hex> [...]"""
import sys,struct,subprocess,re
def secs(d):
    pe=struct.unpack_from('<I',d,60)[0]; ns=struct.unpack_from('<H',d,pe+6)[0]; oh=struct.unpack_from('<H',d,pe+20)[0]
    return [struct.unpack_from('<IIII',d,pe+24+oh+40*i+8) for i in range(ns)]
a,b=open(sys.argv[1],'rb').read(),open(sys.argv[2],'rb').read(); A,B=secs(a),secs(b); vs,va,rs,ro=B[0]
for x in sys.argv[3:]:
    r=int(x,16); o=next(q+r-v for s,v,z,q in A if v<=r<v+max(s,z)); hit=None
    for back,n in ((0,24),(0,12),(-24,20),(-48,20),(8,12),(16,12)):   # stretches without relocated operands
        m=[i.start() for i in re.finditer(re.escape(a[o+back:o+back+n]),b[ro:ro+rs])]
        if m and (len(m)==1 or hit is None): hit=[va+i-back for i in m][:3]
        if m and len(m)==1: break
    out=subprocess.run([r'C:\Program Files\LLVM\bin\llvm-symbolizer.exe','--obj='+sys.argv[2],'--relative-address','--inlines']+['0x%x'%h for h in hit or []],capture_output=True,text=True).stdout if hit else 'not found'
    print('==',x,['%x'%h for h in hit or []]); print(re.sub(r'\n+','\n',out)[:1100])
