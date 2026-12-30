"""12/28: registers and spills of EVERY pipeline AMD's driver has compiled for the game, out of the driver's own cache on disk (reading only; no driver, no compiling: may run beside a game).
usage: spill_cache.py <out.jsonl> [name part of the .parc files, usual: 3b779ae5*a4a986a3]     one JSON line a stage of a pipeline: stage, wave, vgprs, sgprs, scratch bytes a thread, hash of its program"""
import sys,os,glob,mmap,struct,json,re
from concurrent.futures import ProcessPoolExecutor
def un(b,i=0):
    """msgpack, what these notes use of it"""
    c=b[i]; i+=1
    if c<0x80: return c,i
    if c<0x90: n=c&15; k='m'
    elif c<0xa0: n=c&15; k='a'
    elif c<0xc0: n=c&31; return b[i:i+n].decode('latin1'),i+n
    elif c>=0xe0: return c-256,i
    else:
        if c==0xc0: return None,i
        if c in(0xc2,0xc3): return c==0xc3,i
        for t,f in ((0xcc,'>B'),(0xcd,'>H'),(0xce,'>I'),(0xcf,'>Q'),(0xd0,'>b'),(0xd1,'>h'),(0xd2,'>i'),(0xd3,'>q'),(0xca,'>f'),(0xcb,'>d')):
            if c==t: s=struct.calcsize(f); return struct.unpack_from(f,b,i)[0],i+s
        for t,f,k in ((0xd9,'>B','s'),(0xda,'>H','s'),(0xdb,'>I','s'),(0xc4,'>B','b'),(0xc5,'>H','b'),(0xc6,'>I','b'),(0xdc,'>H','a'),(0xdd,'>I','a'),(0xde,'>H','m'),(0xdf,'>I','m')):
            if c==t:
                n=struct.unpack_from(f,b,i)[0]; i+=struct.calcsize(f)
                if k in 'sb': return b[i:i+n].decode('latin1') if k=='s' else b[i:i+n],i+n
                break
        else: raise ValueError(hex(c))
    if k=='a':
        o=[]
        for _ in range(n): v,i=un(b,i); o.append(v)
        return o,i
    o={}
    for _ in range(n): q,i=un(b,i); v,i=un(b,i); o[q]=v
    return o,i
def notes(e):
    """the metadata of one ELF, and its length"""
    so=struct.unpack_from('<Q',e,0x28)[0]; ss,sn=struct.unpack_from('<HH',e,0x3a); end=so+ss*sn
    for k in range(sn):
        t,off,size=struct.unpack_from('<I',e,so+ss*k+4)[0],*struct.unpack_from('<QQ',e,so+ss*k+0x18)
        if t==7:
            p=off
            while p<off+size:
                a,b,ty=struct.unpack_from('<III',e,p); p+=12+(a+3&~3)
                if ty==32: return un(e[p:p+b])[0],end
                p+=b+3&~3
    return None,end
def part(j):
    f,lo,hi=j; fh=open(f,'rb'); m=mmap.mmap(fh.fileno(),0,access=mmap.ACCESS_READ); o=[]; bad=0; i=lo
    while True:
        i=m.find(b'\x7fELF\x02',i,hi)
        if i<0: break
        try:
            d,end=notes(m[i:i+(4<<20)]); P=d['amdpal.pipelines'][0]; H=P.get('.hardware_stages',{}); S=P.get('.shaders',{}); api={k:'%016x%016x'%tuple(v.get('.api_shader_hash',[0,0])[::-1]) for k,v in S.items()}; own={k:v.get('.hardware_mapping') for k,v in S.items()}
            for h,x in H.items():
                who=[k for k in api if h in (own[k] or [])]
                o.append(dict(at=i,file=os.path.basename(f)[-9:],hw=h,api={k:api[k] for k in who},wave=x.get('.wavefront_size'),v=x.get('.vgpr_count'),vmost=x.get('.vgpr_limit'),s=x.get('.sgpr_count'),scr=x.get('.scratch_memory_size',0),lds=x.get('.lds_size',0),grp=x.get('.threadgroup_dimensions'),spill=P.get('.spill_threshold')))
            i+=max(end,64)
        except Exception as e: bad+=1; i+=64
    return o,bad
if __name__=='__main__':
    pat=sys.argv[2] if len(sys.argv)>2 else '3b779ae5*a4a986a3'; F=glob.glob(os.environ['LOCALAPPDATA']+'/AMD/DxcCache/*'+pat+'*.parc'); J=[]
    for f in F:
        n=os.path.getsize(f); J+=[(f,a,min(a+(32<<20),n)) for a in range(0,n,32<<20)]
    out=open(sys.argv[1],'w'); N=bad=0
    with ProcessPoolExecutor(int(os.environ.get('AT','30'))) as x:
        for o,b in x.map(part,J):
            bad+=b; N+=len(o); out.writelines(json.dumps(r)+'\n' for r in o)
    print(len(F),'files,',N,'stages,',bad,'not readable')
