"""A whole function of the title with its samples beside each instruction, ms a frame (12/26). usage: title_fn.py <image> <pack> <fps> <rva hex> [...]"""
import pickle,re,sys,struct,bisect,subprocess,collections as Co
sys.path.insert(0,'@WORK@/victory-cache/scripts'); from titlebase import base; B=base()
f=open(sys.argv[1],'rb').read(); D=pickle.load(open(sys.argv[2],'rb')); fps=float(sys.argv[3]); pe=struct.unpack_from('<I',f,60)[0]; ns=struct.unpack_from('<H',f,pe+6)[0]; oh=struct.unpack_from('<H',f,pe+20)[0]; pref=struct.unpack_from('<Q',f,pe+48)[0]
sec=[struct.unpack_from('<IIII',f,pe+24+oh+40*i+8) for i in range(ns)]; off=lambda r: next(ro+r-va for vs,va,rs,ro in sec if va<=r<va+max(vs,rs))
xr,xs=struct.unpack_from('<II',f,pe+24+112+24); o=off(xr); fs=sorted(struct.unpack_from('<II',f,o+12*i) for i in range(xs//12)); cs=D['cs']; u=1/((max(c[0] for c in cs)-min(c[0] for c in cs))/1e6*fps)
C=Co.Counter(int(ip,16)-B for ip in D['ip'])
for a in sys.argv[4:]:
    g=int(a,16); i=bisect.bisect_right(fs,(g,1<<40))-1; s,e=fs[i]; print('== %x..%x  %d bytes  %.2f ms own'%(s,e,e-s,sum(C[x] for x in range(s,e))*u))
    t=subprocess.run(['C:/Program Files/LLVM/bin/llvm-objdump.exe','-d','--no-show-raw-insn','--x86-asm-syntax=intel','--start-address='+hex(pref+s),'--stop-address='+hex(pref+e),sys.argv[1]],capture_output=True,text=True,errors='replace').stdout
    for m in re.finditer(r'^\s*([0-9a-f]+):\s*(.*)$',t,re.M): r=int(m[1],16)-pref; print('%5s %7x  %s'%('%.2f'%(C[r]*u) if C[r]*u>=.01 else '',r,re.sub(r'<.*?>','',m[2].replace('\t',' ')).replace(hex(pref)[:7],'')))
