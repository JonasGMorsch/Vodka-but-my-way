"""widen_tiles.py <pack> <out folder>: the programs of a pack that read the lighting tile list in the old layout (x 8 bits, y from bit 8) made to read the wide one
(x 9 bits, y from bit 9, bit 0 of the kind given back), as Vodka's d43fc841 did in its own. For LARP_PC_RENDER_SWAP: <hash>.compute.dxil and .bindings. 12/28.
Three instructions a program; the rest stays as it is. A program without exactly one such place is refused."""
import sys,os,re,ctypes as C,subprocess
sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
K='C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/'; DX=K+'dxc.exe'
NAMES='1250dc0656b3c091 17829ac71aab4e8d 221925bf9ed4e06e 22f3f0f74693bff9 534b3645dd344ab2 693d1d787d4a22eb 7ec122fc9eedf367 813783478ebb80e6 a1b20bc47e3c9597 a41f0b553a07e79d afeea48bbb9913ad e8c962358d862e3f fb515ca95d694c18 ffd9788ba9fec033'.split()
def widen(t):
    A=dict((m[2],m[0]) for m in re.finditer(r'^  (%\d+) = and i32 (%\d+), 255\b.*$',t,re.M))
    B=dict((m[2],m[0]) for m in re.finditer(r'^  (%\d+) = call i32 @dx\.op\.tertiary\.i32\(i32 52, i32 8, i32 8, i32 (%\d+)\).*$',t,re.M))
    D=dict((m[2],m[0]) for m in re.finditer(r'^  (%\d+) = lshr i32 (%\d+), 16\b.*$',t,re.M))
    D.update((m[2],m[0]) for m in re.finditer(r'^  (%\d+) = call i32 @dx\.op\.tertiary\.i32\(i32 52, i32 16, i32 16, i32 (%\d+)\).*$',t,re.M))
    both=[v for v in A if v in B and v in D]
    if len(both)!=1: return None,'%d places (and %d, y %d, kind %d)'%(len(both),len(A),len(B),len(D))
    v=both[0]
    for l in (A[v],B[v],D[v]):
        if t.count(l+'\n')!=1: return None,'a line twice'
    t=t.replace(A[v],A[v].replace(v+', 255',v+', 511')).replace(B[v],B[v].replace('i32 8, i32 8,','i32 8, i32 9,'))
    n=D[v].split(' = ')[0].strip(); t=t.replace(D[v],D[v].replace(n+' = ','%tile_kind = ',1)+'\n  '+n+' = or i32 %tile_kind, 1')
    return t,v
# --- the assembler and the validator of dxcompiler.dll, by their COM interfaces
class G(C.Structure): _fields_=[('a',C.c_uint32),('b',C.c_uint16),('c',C.c_uint16),('d',C.c_ubyte*8)]
def guid(s): h=s.replace('-',''); return G(int(h[:8],16),int(h[8:12],16),int(h[12:16],16),(C.c_ubyte*8)(*bytes.fromhex(h[16:])))
def call(p,i,*a,ty=()): f=C.WINFUNCTYPE(C.c_long,C.c_void_p,*ty)(C.cast(C.cast(p,C.POINTER(C.c_void_p))[0],C.POINTER(C.c_void_p))[i]); return f(p,*a)
def make(dll,cls,iid):
    p=C.c_void_p(); r=dll.DxcCreateInstance(C.byref(guid(cls)),C.byref(guid(iid)),C.byref(p)); assert r>=0 and p,hex(r&0xffffffff); return p
os.add_dll_directory(K.replace('/','\\')); dxil=C.WinDLL(K+'dxil.dll'); dxc=C.WinDLL(K+'dxcompiler.dll')
UTILS=make(dxc,'6245d6af-66e0-48fd-80b4-4d271796748c','4605c4cb-2019-492a-ada4-65f20bb7d67f')
ASM=make(dxc,'d728db68-f903-4f80-94cd-dccf76ec7151','091f7a26-1c1f-4948-904b-e6e3a8a771d5')
VAL=make(dxil,'8ca3e215-f728-4cf3-8cdd-88af917587a1','a6e82bd2-1fd7-4826-9811-2857e797f49a')
def blob(b):
    p=C.c_void_p(); r=call(UTILS,6,b,len(b),0,C.byref(p),ty=(C.c_char_p,C.c_uint32,C.c_uint32,C.c_void_p)); assert r>=0,hex(r&0xffffffff); return p   # CreateBlob
def data(p):
    a=C.WINFUNCTYPE(C.c_void_p,C.c_void_p)(C.cast(C.cast(p,C.POINTER(C.c_void_p))[0],C.POINTER(C.c_void_p))[3])(p); n=C.WINFUNCTYPE(C.c_size_t,C.c_void_p)(C.cast(C.cast(p,C.POINTER(C.c_void_p))[0],C.POINTER(C.c_void_p))[4])(p); return C.string_at(a,n) if n else b''
def result(p,what):
    s=C.c_long(); call(p,3,C.byref(s),ty=(C.c_void_p,)); o=C.c_void_p()
    if s.value<0: call(p,5,C.byref(o),ty=(C.c_void_p,)); raise SystemExit(what+': '+data(o).decode(errors='replace')[:1500])
    call(p,4,C.byref(o),ty=(C.c_void_p,)); return o
def assemble(text):
    r=C.c_void_p(); h=call(ASM,3,blob(text.encode()),C.byref(r),ty=(C.c_void_p,C.c_void_p)); assert h>=0,hex(h&0xffffffff)
    o=result(r,'not assembled'); r=C.c_void_p(); h=call(VAL,3,o,1,C.byref(r),ty=(C.c_void_p,C.c_uint32,C.c_void_p)); assert h>=0,hex(h&0xffffffff)   # in place: signs it
    result(r,'not valid'); return data(o)
if __name__=='__main__':
    pack,O=sys.argv[1:3]; os.makedirs(O,exist_ok=True); f,R=regs.rows(pack); F=open(pack,'rb'); bad=0
    for h in NAMES:
        k=(int(h,16),3,0); p='%s/%s.compute.dxil'%(O,h); code=regs.code(F,R[k]); open(p+'.was','wb').write(code)
        t=subprocess.run([DX,'-dumpbin',(p+'.was').replace('/','\\')],capture_output=True,text=True,errors='replace').stdout
        n,why=widen(t)
        if n is None: print(h,'REFUSED',why); bad+=1; continue
        # (first whether the tool gives back the same program when nothing is changed)
        same=assemble(t); again=subprocess.run([DX,'-dumpbin','-'],capture_output=True) if False else None
        new=assemble(n); open(p,'wb').write(new); u=subprocess.run([DX,'-dumpbin',p.replace('/','\\')],capture_output=True,text=True,errors='replace').stdout
        body=lambda s:[re.sub(r'\s*;.*','',x) for x in s[s.index('define void @main'):].split('\n') if x.strip()]
        a,b=body(t),body(u); import difflib; d=[x for x in difflib.unified_diff(a,b,lineterm='',n=0) if x[0] in '+-' and x[:3] not in('+++','---')]
        print(h,'%d -> %d bytes'%(len(code),len(new)),'value',why,'| wave',re.findall(r'WaveSize=\d+',t),re.findall(r'WaveSize=\d+',u),'| lines that differ',len(d)); 
        if h in('a1b20bc47e3c9597','1250dc0656b3c091'): print('\n'.join('    '+x[:120] for x in d[:12]))
    print('refused',bad)
