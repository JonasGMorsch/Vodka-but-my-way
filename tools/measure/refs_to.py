"""Every place in the title's code that names a data address, relative or from the image's start, with its function and the instruction (12/26). usage: refs_to.py <image> <rva from> [bytes]"""
import sys,struct,bisect,subprocess,re
p=sys.argv[1]; f=open(p,'rb').read(); A=int(sys.argv[2],16); N=int(sys.argv[3],0) if len(sys.argv)>3 else 8
import numpy as np
pe=struct.unpack_from('<I',f,60)[0]; ns=struct.unpack_from('<H',f,pe+6)[0]; oh=struct.unpack_from('<H',f,pe+20)[0]; pref=struct.unpack_from('<Q',f,pe+48)[0]
S=[struct.unpack_from('<IIII',f,pe+24+oh+40*i+8)+(struct.unpack_from('<I',f,pe+24+oh+40*i+36)[0],) for i in range(ns)]; off=lambda r: next(ro+r-va for vs,va,rs,ro,_ in S if va<=r<va+max(vs,rs))
xr,xs=struct.unpack_from('<II',f,pe+24+112+24); o=off(xr); fs=sorted(struct.unpack_from('<II',f,o+12*i) for i in range(xs//12)); st=[a for a,_ in fs]
B='C:/Program Files/LLVM/bin/llvm-objdump.exe'; out={}
for vs,va,rs,ro,ch in S:
    if not ch&0x20000000: continue
    b=np.frombuffer(f,np.uint8,min(vs,rs),ro)
    for sh in range(4):
        d=np.frombuffer(b[sh:sh+(len(b)-sh)//4*4].tobytes(),'<i4').astype(np.int64); at=va+sh+4*np.arange(len(d))
        for how,t in (('abs',d),)+tuple(('rip',at+4+k+d) for k in(0,1,2,4)):
            for i in np.nonzero((t>=A)&(t<A+N))[0]: out.setdefault(int(at[i]),how)
# (12/26: leaf functions are in no function table: those hits are read from the padding before them.)
ends=lambda a: fs[bisect.bisect_right(st,a)-1][1]
for a in sorted(x for x in out if ends(x)<=x):
    lo=max(ends(a),a-600); c=f[off(lo):off(lo)+(a-lo)]; g=lo+max(c.rfind(b'\xcc\xcc'),-2)+2
    t=subprocess.run([B,'-d','--no-show-raw-insn','--x86-asm-syntax=intel','--start-address='+hex(pref+g),'--stop-address='+hex(pref+a+12),p],capture_output=True,text=True,errors='replace').stdout
    for l in t.split('\n'):
        m=re.match(r'\s*([0-9a-f]+):\s*(.*)',l)
        if m and int(m[1],16)-pref<=a<int(m[1],16)-pref+12 and re.search(r'# 0x([0-9a-f]+)|\+ 0x([0-9a-f]+)\]',l):
            x=re.search(r'# 0x([0-9a-f]+)',l); y=re.search(r'\+ 0x([0-9a-f]+)\]',l)
            if (x and A<=int(x[1],16)-pref<A+N) or (y and A<=int(y[1],16)<A+N): print('%7x in %7x (leaf)  %s'%(int(m[1],16)-pref,g,m[2].replace('\t',' ')[:120]))
fn=sorted({st[bisect.bisect_right(st,a)-1] for a in out if bisect.bisect_right(st,a)})
for g in fn:
    e=fs[bisect.bisect_right(st,g)-1][1]
    t=subprocess.run([B,'-d','--no-show-raw-insn','--x86-asm-syntax=intel','--start-address='+hex(pref+g),'--stop-address='+hex(pref+e),p],capture_output=True,text=True,errors='replace').stdout
    for l in t.split('\n'):
        m=re.match(r'\s*([0-9a-f]+):\s*(.*)',l)
        if not m: continue
        a=int(m[1],16)-pref; x=re.search(r'# 0x([0-9a-f]+)',l); y=re.search(r'\+ 0x([0-9a-f]+)\]',l)
        hit=(x and A<=int(x[1],16)-pref<A+N) or (y and A<=int(y[1],16)<A+N)
        if hit: print('%7x in %7x  %s'%(a,g,m[2].replace('\t',' ')[:120]))
