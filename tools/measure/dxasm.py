"""12/26: assembles DXIL text (dxc -dumpbin) into a container with IDxcAssembler (no validation signature needed for the driver's compiler). dxasm.py <in.ll> <out.dxil>"""
import ctypes as C,sys,uuid
DLL='C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/dxcompiler.dll'
class G(C.Structure): _fields_=[('b',C.c_ubyte*16)]
def g(s): return G((C.c_ubyte*16)(*uuid.UUID(s).bytes_le))
d=C.WinDLL(DLL); mk=d.DxcCreateInstance; mk.argtypes=[C.POINTER(G),C.POINTER(G),C.POINTER(C.c_void_p)]
def call(o,i,*a,t=()): 
    v=C.cast(C.cast(o,C.POINTER(C.c_void_p))[0],C.POINTER(C.c_void_p)); return C.WINFUNCTYPE(C.c_long,C.c_void_p,*t)(v[i])(o,*a)
def new(c,i): p=C.c_void_p(); r=mk(C.byref(g(c)),C.byref(g(i)),C.byref(p)); assert r==0,hex(r&0xffffffff); return p
def blob(b): 
    f=C.WINFUNCTYPE(C.c_void_p,C.c_void_p)(C.cast(C.cast(b,C.POINTER(C.c_void_p))[0],C.POINTER(C.c_void_p))[3]); s=C.WINFUNCTYPE(C.c_size_t,C.c_void_p)(C.cast(C.cast(b,C.POINTER(C.c_void_p))[0],C.POINTER(C.c_void_p))[4]); return C.string_at(f(b),s(b))
def assemble(text):
    lib=new('6245d6af-66e0-48fd-80b4-4d271796748c','e5204dc7-d18c-4c3c-bdfb-851673980fe7'); a=new('d728db68-f903-4f80-94cd-dccf76ec7151','091f7a26-1c1f-4948-904b-e6e3a8a771d5')
    t=text.encode(); b=C.c_void_p(); r=call(lib,6,t,len(t),65001,C.byref(b),t=(C.c_char_p,C.c_uint32,C.c_uint32,C.POINTER(C.c_void_p))); assert r==0,('blob',hex(r&0xffffffff))
    o=C.c_void_p(); r=call(a,3,b,C.byref(o),t=(C.c_void_p,C.POINTER(C.c_void_p))); assert r==0,hex(r&0xffffffff)
    st=C.c_long(); call(o,3,C.byref(st),t=(C.POINTER(C.c_long),)); x=C.c_void_p()
    if st.value: call(o,5,C.byref(x),t=(C.POINTER(C.c_void_p),)); raise SystemExit('assembler: '+blob(x).decode('latin1')[:1500])
    call(o,4,C.byref(x),t=(C.POINTER(C.c_void_p),)); return blob(x)
def sign(b):
    """Validates and signs in place (dxil.dll)."""
    global mk
    x=C.WinDLL(DLL.replace('dxcompiler','dxil')).DxcCreateInstance; x.argtypes=mk.argtypes; old,mk=mk,x
    try: v=new('8ca3e215-f728-4cf3-8cdd-88af917587a1','a6e82bd2-1fd7-4826-9811-2857e797f49a')
    finally: mk=old
    lib=new('6245d6af-66e0-48fd-80b4-4d271796748c','e5204dc7-d18c-4c3c-bdfb-851673980fe7'); q=C.c_void_p(); r=call(lib,6,b,len(b),0,C.byref(q),t=(C.c_char_p,C.c_uint32,C.c_uint32,C.POINTER(C.c_void_p))); assert r==0
    o=C.c_void_p(); r=call(v,3,q,1,C.byref(o),t=(C.c_void_p,C.c_uint32,C.POINTER(C.c_void_p))); assert r==0,hex(r&0xffffffff)
    st=C.c_long(); call(o,3,C.byref(st),t=(C.POINTER(C.c_long),)); x=C.c_void_p()
    if st.value: call(o,5,C.byref(x),t=(C.POINTER(C.c_void_p),)); raise SystemExit('validator: '+blob(x).decode('latin1')[:1500])
    return blob(q)
if __name__=='__main__': open(sys.argv[2],'wb').write(sign(assemble(open(sys.argv[1],encoding='utf-8',errors='replace').read())))
