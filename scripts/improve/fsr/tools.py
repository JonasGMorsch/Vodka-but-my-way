"""Microsoft's shader compiler as the scripts here use it: a program's text, its passes over one, and back. SPDX-License-Identifier: GPL-3.0-or-later"""
import ctypes as C,os,re,struct,sys
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','direct')); import dxasm as A
def vt(o,i,*a,t=()): return C.WINFUNCTYPE(C.c_long,C.c_void_p,*t)(C.cast(C.cast(o,C.POINTER(C.c_void_p))[0],C.POINTER(C.c_void_p))[i])(o,*a)
OPT=('ae2cd79f-cc22-453f-9b6b-b124e7a5204c','25740e2e-9cba-401b-9119-4fb42f39f270'); LIB=('6245d6af-66e0-48fd-80b4-4d271796748c','e5204dc7-d18c-4c3c-bdfb-851673980fe7')
def module(b):
    """The program's bitcode out of its container."""
    for i in range(struct.unpack_from('<I',b,28)[0]):
        q=struct.unpack_from('<I',b,32+4*i)[0]
        if b[q:q+4]==b'DXIL': z=q+8; off,size=struct.unpack_from('<II',b,z+16); return b[z+8+off:z+8+off+size]
def text(b,passes=()):
    """The text of a container, after some of the compiler's passes."""
    lib=A.new(*LIB); m=module(b); q=C.c_void_p(); r=vt(lib,6,m,len(m),0,C.byref(q),t=(C.c_char_p,C.c_uint32,C.c_uint32,C.POINTER(C.c_void_p))); assert r==0
    ps=[*passes,'-S']; a=(C.c_wchar_p*len(ps))(*ps); out,txt=C.c_void_p(),C.c_void_p()
    r=vt(A.new(*OPT),5,q,a,len(ps),C.byref(out),C.byref(txt),t=(C.c_void_p,C.POINTER(C.c_wchar_p),C.c_uint32,C.POINTER(C.c_void_p),C.POINTER(C.c_void_p)))
    if r: raise RuntimeError('the compiler: %08x'%(r&0xffffffff))
    return A.blob(txt).decode('latin1')
def strip(t):
    """Without the declarations nobody uses, which the validator does not take."""
    for f in set(re.findall(r'^declare .*@([\w.]+)\(',t,re.M)):
        if t.count('@'+f+'(')==1: t=re.sub(r'^declare .*@'+re.escape(f)+r'\(.*\n','',t,flags=re.M)
    return t
def clean(t,passes=('-dce','-adce')): return strip(text(A.assemble(strip(t)),passes))
def program(t): return A.sign(A.assemble(t))
def named(t):
    """Names in place of numbers, which have to stand in order."""
    pre,rest=t.split('define void',1); sig,rest=rest.split('{\n',1); body,tail=rest.split('\n}',1)
    body=re.sub(r'(?m)^; <label>:(\d+)',r'n\1:',body); body=re.sub(r'%0\b','%entry',body); body=re.sub(r'%(\d+)\b',r'%n\1',body)
    return pre+'define void'+sig+'{\nentry:\n'+body+'\n}'+tail
