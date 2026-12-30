"""Ranks a drive's programs by card time beside registers (rga, gfx1030) and the console's own count. (12/24)
usage: py -3 -I spill_rank.py <victory.log> <saved shaders dir> <replacement pack> <out dir> [n]"""
import re,sys,os,subprocess,collections,glob
from concurrent.futures import ThreadPoolExecutor
log,S,P,O=sys.argv[1:5]; N=int(sys.argv[5]) if len(sys.argv)>5 else 70; os.makedirs(O,exist_ok=True)
RGA='@WORK@/tools/rga/rga.exe'; T=collections.Counter(); K=0
for l in open(log,encoding='utf-8',errors='replace'):
    if "card's time by what ran" not in l: continue
    K+=1
    for m in re.finditer(r'(compute|draws:) ((?:(?:vertex|mesh|pixel) )?[0-9a-f]{16}(?: \+ pixel ([0-9a-f]{16}))?) ([0-9.]+) \(',l):
        if m[1]=='compute': T[(m[2],'compute')]+=float(m[4])
        elif m[3]: T[(m[3],'pixel')]+=float(m[4])
C={}
for f in glob.glob('@WORK@/victory-cache/rga/*.tsv'):
    for l in open(f,encoding='utf-8',errors='replace'):
        p=l.rstrip().split('\t')
        if len(p)==4 and re.match(r'[0-9a-f]{16}\.',p[0]) and p[3].isdigit(): C[p[0]]=(p[2],p[3])
DXC='C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/dxc.exe'
import struct
def rootsig(d,o):
    """A root signature with every register the container's PSV0 lists."""
    b=open(d,'rb').read(); n=struct.unpack_from('<I',b,28)[0]; r=[]
    for i in range(n):
        q=struct.unpack_from('<I',b,32+4*i)[0]
        if b[q:q+4]!=b'PSV0': continue
        q+=8; q+=4+struct.unpack_from('<I',b,q)[0]; c=struct.unpack_from('<I',b,q)[0]; q+=4
        if c:
            z=struct.unpack_from('<I',b,q)[0]; q+=4
            r=[struct.unpack_from('<4I',b,q+z*j) for j in range(c)]
    a=['RootFlags(ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT|CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED|SAMPLER_HEAP_DIRECTLY_INDEXED)']
    for t,sp,lo,hi in r:
        k='unbounded' if hi==0xffffffff else str(hi-lo+1); one=lo==hi
        if t==1: a.append('StaticSampler(s%d,space=%d)'%(lo,sp))
        elif t==2: a.append('CBV(b%d,space=%d)'%(lo,sp) if one else 'DescriptorTable(CBV(b%d,space=%d,numDescriptors=%s))'%(lo,sp,k))
        elif t in(4,5) and one: a.append('SRV(t%d,space=%d)'%(lo,sp))
        elif t in(3,4,5): a.append('DescriptorTable(SRV(t%d,space=%d,numDescriptors=%s))'%(lo,sp,k))
        elif t in(7,8) and one: a.append('UAV(u%d,space=%d)'%(lo,sp))
        else: a.append('DescriptorTable(UAV(u%d,space=%d,numDescriptors=%s))'%(lo,sp,k))
    open(o+'.hlsl','w').write('#define RS "'+','.join(a)+'"\n')
    e=subprocess.run([DXC,'-nologo','-T','rootsig_1_1','-E','RS',o+'.hlsl','-Fo',o+'.rs'],capture_output=True,text=True)
    return e.stderr
def one(k):
    (h,st),ms=k; n=h+'.'+st; rep=os.path.exists(P+'/'+n+'.dxil'); d=(P if rep else S)+'/'+n+'.dxil'
    if not os.path.exists(d): return ms,n,rep,'no file'
    o=O+'/'+n+('.r' if rep else '')+'.txt'
    e=rootsig(d,o)
    if not os.path.exists(o+'.rs'): return ms,n,rep,'root signature: '+e[:90]
    c=[RGA,'-s','dx12','-c','gfx1030','--cs-blob' if st=='compute' else '--ps-blob',d,'--rs-bin',o+'.rs','-a',o]
    if st!='compute': c+=['--gpso','@WORK@/victory-cache/rga/template.gpso']
    try: r=subprocess.run(c,capture_output=True,timeout=150,creationflags=0x40)
    except subprocess.TimeoutExpired: return ms,n,rep,'timeout'
    f=glob.glob(O+'/gfx1030_'+os.path.basename(o)[:-4]+'_*')
    if not f: return ms,n,rep,'rga failed '+(r.stdout+r.stderr).decode('latin1').replace('\r\n',' ')[60:200]
    L=open(f[0]).read().splitlines(); v=dict(zip(L[0].split(','),L[1].split(',')))
    return ms,n,rep,'VGPR %3s SGPR %3s scratch %5s spills v%s s%s isa %6s'%tuple(v[x] for x in('USED_VGPRs','USED_SGPRs','SCRATCH_MEM','VGPR_SPILLS','SGPR_SPILLS','ISA_SIZE'))
with ThreadPoolExecutor(28) as x: R=list(x.map(one,T.most_common(N)))
print('blocks',K,'listed ms/frame %.2f'%(sum(T.values())/K))
for ms,n,rep,t in R: print('%6.3f ms %s %s %s | console wave,VGPR %s'%(ms/K,n,'OURS ' if rep else 'trans',t,C.get(n,'-')))
