"""12/26: registers and waves that fit, of DXIL programs, with the installed AMD driver's compiler (no work on the card).
RDNA 2: 16 wave slots a SIMD, 1024 registers a lane; wave32 takes them by 16, wave64 (two halves: 512) by 8.
usage as a tool: regs.py pack <pack> <timed victory.log> <out dir> [n]   ranks the programs of a timed drive as the PACK has them
as a module: compile(path) -> dict(v,s,scr,wave,isa,waves,threads)"""
import sys,os,re,subprocess,struct,collections,json,threading
from concurrent.futures import ThreadPoolExecutor
RG='@WORK@/tools/rga/utils/'; BE=RG+'dx12/dx12_backend.exe'; RO=RG+'lc/opencl/bin/llvm-readobj.exe'; OD=RG+'lc/opencl/bin/llvm-objdump.exe'
_src=open('@WORK@/victory-cache/scripts/spill_rank_direct.py').read(); _ns=dict(os=os,subprocess=subprocess); exec(re.search(r"DXC=.*?(?=def one)",_src,re.S).group(0),_ns); rootsig=_ns['rootsig']
def fit(v,wave):
    if wave==64: w=min(16,512//max(8,(v+7)//8*8))
    else: w=min(16,1024//max(16,(v+15)//16*16))
    return w,w*wave
def lds_waves(lds,group,wave):
    """Waves a SIMD that group memory leaves room for: 128 KB for the four SIMDs of a pair of units, given out by 1024 bytes a group (12/26: ray queries take 4096 for each 32 lanes, so never more than 8)."""
    if not lds: return 16
    per=-(-max(group,1)//wave); return max(1,min(16,131072//((lds+1023)//1024*1024)*per//4))
def group(d):
    b=open(d,'rb').read(); n=struct.unpack_from('<I',b,28)[0]
    for i in range(n):
        q=struct.unpack_from('<I',b,32+4*i)[0]
        if b[q:q+4]==b'PSV0':
            z=struct.unpack_from('<I',b,q+8)[0]
            if z>=48: return max(1,struct.unpack_from('<I',b,q+12+36)[0])*max(1,struct.unpack_from('<I',b,q+12+40)[0])*max(1,struct.unpack_from('<I',b,q+12+44)[0])
    return 0
def compile(d,o=None,keep=False,limit=170):
    o=o or d; b=o+'.bin'
    if os.path.exists(b): os.remove(b)
    if not os.path.exists(o+'.rs'): rootsig(d,o)
    if not os.path.exists(o+'.rs'): return dict(why='root signature')
    try: r=subprocess.run([BE,'--comp-dxbc',os.path.normpath(d),'--rs-bin',os.path.normpath(o+'.rs'),'-b',os.path.normpath(b)],capture_output=True,timeout=limit)
    except subprocess.TimeoutExpired: return dict(why='timeout')
    if not os.path.exists(b): return dict(why='refused '+(r.stdout+r.stderr).decode('latin1')[-160:].replace('\r\n',' '))
    n=subprocess.run([RO,'--notes',b],capture_output=True,text=True,errors='replace').stdout
    def g(k):
        m=re.search(r'\.'+k+r':\s*(\S+)',n); return m and m.group(1)
    v=int(g('vgpr_count') or -1); wave=int(g('wavefront_size') or 0); out=dict(v=v,s=int(g('sgpr_count') or -1),scr=int(g('scratch_memory_size') or 0),wave=wave,isa=os.path.getsize(b))
    if wave:
        w,_=fit(v,wave); out['lds']=int(g('lds_size') or 0); out['grp']=group(d); l=lds_waves(out['lds'],out['grp'] or wave,wave); out['byregs'],out['bylds']=w,l; out['waves']=min(w,l); out['threads']=out['waves']*wave
    if not keep: os.remove(b)
    return out
def rows(pack):
    f=open(pack,'rb'); h=f.read(16); assert h[:8]==b'HUSTLER2'; n=struct.unpack_from('<I',h,8)[0]; t=f.read(56*n); R={}
    for i in range(n):
        r=t[56*i:56*i+56]; R[(struct.unpack_from('<Q',r)[0],r[8],r[9])]=(struct.unpack_from('<Q',r,16)[0],struct.unpack_from('<I',r,12)[0],struct.unpack_from('<I',r,48)[0])
    return f,R
def code(f,row): f.seek(row[0]+row[2]); return f.read(row[1])
def times(log):
    T=collections.Counter(); r=re.findall(r"the card's time per frame over 300 frames.*",open(log,encoding='utf-8',errors='replace').read())[-3:]
    for l in r:
        for ms,h in re.findall(r'\| ([\d.]+) ms \([\d.]+x\) cs=([0-9a-f]{16})',l): T[h]+=float(ms)/len(r)
    return T
NAMES={l.split()[0]:l.split(None,2)[1:] for l in open('@WORK@/victory-cache/shader-names.txt') if len(l.split())>2}
C={}
import glob
for _f in glob.glob('@WORK@/victory-cache/rga/*.tsv'):
    for _l in open(_f,encoding='utf-8',errors='replace'):
        p=_l.rstrip().split('\t')
        if len(p)==4 and re.match(r'[0-9a-f]{16}\.',p[0]) and p[3].isdigit() and p[2].isdigit(): C[p[0]]=(int(p[2]),int(p[3]))
if __name__=='__main__':
    pack,log,O=sys.argv[2:5]; N=int(sys.argv[5]) if len(sys.argv)>5 else 130; os.makedirs(O,exist_ok=True); f,R=rows(pack); T=times(log); L=threading.Lock(); W=set(x[:16] for x in os.listdir('@WORK@/runners/hustler/run/own/pack/v7/written') if x.endswith('.compute.dxil'))
    def one(k):
        h,ms=k; key=[x for x in R if x[0]==int(h,16) and x[1]==3]
        if not key: return ms,h,dict(why='not in the pack')
        p=O+'/'+h+'.compute.dxil'; b=None
        with L: b=code(f,R[key[0]])
        open(p,'wb').write(b); return ms,h,compile(p,keep=True)
    print('listed ms',round(sum(T.values()),2),'programs',len(T)); A=[]
    with ThreadPoolExecutor(2) as x:
        for ms,h,r in x.map(one,T.most_common(N)):
            c=C.get(h+'.compute'); ct=fit(c[1],c[0]) if c else (0,0); A.append(dict(ms=ms,h=h,con=c,**r)); w='written' if h in W else 'ours   '
            print('%6.3f ms %s %s %s | console w%s v%s threads %s | %s'%(ms,h,w,'w%d v%3d s%3d scr %d isa %6d: %2d waves %4d threads'%(r['wave'],r['v'],r['s'],r['scr'],r['isa'],r['waves'],r['threads']) if 'v' in r and r['wave'] else str(r),*(c or ('?','?')),ct[1],' '.join(NAMES.get(h,['?'])).strip()[:60]),flush=True)
    json.dump(A,open(O+'/census.json','w'))
