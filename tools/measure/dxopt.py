"""12/29: runs passes of Microsoft's shader compiler over a finished DXIL program (IDxcOptimizer of dxcompiler.dll), assembles and signs it again.
as a tool: dxopt.py list | dxopt.py <in.dxil> <out.dxil> [pass ...]      as a module: run(bytes, passes) -> bytes"""
import sys,os,ctypes as C,struct
sys.path.insert(0,'@WORK@/GTA6/PrivateBuildV8/prs/ports/scripts/improve/direct'); import dxasm as A
def vt(o,i,*a,t=()): return C.WINFUNCTYPE(C.c_long,C.c_void_p,*t)(C.cast(C.cast(o,C.POINTER(C.c_void_p))[0],C.POINTER(C.c_void_p))[i])(o,*a)
OPT=('ae2cd79f-cc22-453f-9b6b-b124e7a5204c','25740e2e-9cba-401b-9119-4fb42f39f270'); LIB=('6245d6af-66e0-48fd-80b4-4d271796748c','e5204dc7-d18c-4c3c-bdfb-851673980fe7')
def passes():
    o=A.new(*OPT); n=C.c_uint32(); vt(o,3,C.byref(n),t=(C.POINTER(C.c_uint32),)); L=[]
    for i in range(n.value):
        p=C.c_void_p(); vt(o,4,i,C.byref(p),t=(C.c_uint32,C.POINTER(C.c_void_p))); s=C.c_wchar_p(); vt(p,3,C.byref(s),t=(C.POINTER(C.c_wchar_p),)); L.append(s.value)
    return L
def module(b):
    """The program's bitcode out of its container."""
    n=struct.unpack_from('<I',b,28)[0]
    for i in range(n):
        q=struct.unpack_from('<I',b,32+4*i)[0]
        if b[q:q+4]==b'DXIL': z=q+8; off,size=struct.unpack_from('<II',b,z+16); return b[z+8+off:z+8+off+size]
def run(b,ps):
    lib=A.new(*LIB); m=module(b); q=C.c_void_p(); r=vt(lib,6,m,len(m),0,C.byref(q),t=(C.c_char_p,C.c_uint32,C.c_uint32,C.POINTER(C.c_void_p))); assert r==0
    o=A.new(*OPT); a=(C.c_wchar_p*len(ps))(*ps); out=C.c_void_p(); txt=C.c_void_p()
    r=vt(o,5,q,a,len(ps),C.byref(out),C.byref(txt),t=(C.c_void_p,C.POINTER(C.c_wchar_p),C.c_uint32,C.POINTER(C.c_void_p),C.POINTER(C.c_void_p)))
    if r: raise RuntimeError('optimizer %08x %s'%(r&0xffffffff,A.blob(txt)[:300] if txt.value else ''))
    return A.blob(out) if out.value else b'',(A.blob(txt).decode('latin1') if txt.value else '')
if __name__=='__main__':
    if sys.argv[1]=='list': print(' '.join(passes()))
    else:
        b,t=run(open(sys.argv[1],'rb').read(),sys.argv[3:] or ['-instcombine','-S']); print(len(b),len(t)); open(sys.argv[2],'wb').write(b); print(t[:600])
