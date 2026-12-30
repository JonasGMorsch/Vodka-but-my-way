"""Pixel programs of a drive by card time, with registers (rga compiles each with the mesh or vertex program it ran with). (12/24)
usage: py -3 -I ps_rank.py <victory.log> <saved shaders> <pack> <out> [n]"""
import re,sys,os,subprocess,collections,glob,struct
from concurrent.futures import ThreadPoolExecutor
log,S,P,O=sys.argv[1:5]; N=int(sys.argv[5]) if len(sys.argv)>5 else 40; os.makedirs(O,exist_ok=True)
RGA='@WORK@/tools/rga/rga.exe'; DXC='C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/dxc.exe'
T=collections.Counter(); K=0
for l in open(log,encoding='utf-8',errors='replace'):
    if "card's time by what ran" not in l: continue
    K+=1
    for m in re.finditer(r'draws: (vertex|mesh) ([0-9a-f]{16}) \+ pixel ([0-9a-f]{16}) ([0-9.]+) \(',l): T[(m[1],m[2],m[3])]+=float(m[4])
C={}
for f in glob.glob('@WORK@/victory-cache/rga/*.tsv'):
    for l in open(f,encoding='utf-8',errors='replace'):
        p=l.rstrip().split('\t')
        if len(p)==4 and p[3].isdigit(): C[p[0]]=(p[2],p[3])
def parts(d):
    b=open(d,'rb').read(); n=struct.unpack_from('<I',b,28)[0]; o={}
    for i in range(n):
        q=struct.unpack_from('<I',b,32+4*i)[0]; o[b[q:q+4]]=b[q+8:q+8+struct.unpack_from('<I',b,q+4)[0]]
    return o
def binds(d):
    b=parts(d).get(b'PSV0',b''); r=[]
    if b:
        q=4+struct.unpack_from('<I',b,0)[0]; c=struct.unpack_from('<I',b,q)[0]; q+=4
        if c: z=struct.unpack_from('<I',b,q)[0]; q+=4; r=[struct.unpack_from('<4I',b,q+z*j) for j in range(c)]
    return r
def outs(d):
    b=parts(d).get(b'OSG1'); return struct.unpack_from('<I',b,0)[0] if b else 1
def pick(n): return (P if os.path.exists(P+'/'+n+'.dxil') else S)+'/'+n+'.dxil'
def rs(ds,o):
    a=['RootFlags(ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT|CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED|SAMPLER_HEAP_DIRECTLY_INDEXED)']; tab=[]
    for t,sp,lo,hi in sorted({x for d in ds for x in binds(d)}):
        k='unbounded' if hi==0xffffffff else str(hi-lo+1); one=lo==hi
        if t==1: a.append('StaticSampler(s%d,space=%d)'%(lo,sp))
        elif t==2 and one: a.append('CBV(b%d,space=%d)'%(lo,sp))
        elif t in(4,5) and one and sp==1: a.append('SRV(t%d,space=%d)'%(lo,sp))
        elif t in(7,8) and one and sp==1: a.append('UAV(u%d,space=%d)'%(lo,sp))
        else: tab.append('%s(%s%d,space=%d,numDescriptors=%s)'%((('CBV','b') if t==2 else ('SRV','t') if t<6 else ('UAV','u'))+(lo,sp,k)))
    if tab: a.append('DescriptorTable('+','.join(tab)+')')
    open(o+'.hlsl','w').write('#define RS "'+','.join(a)+'"\n')
    return subprocess.run([DXC,'-nologo','-T','rootsig_1_1','-E','RS',o+'.hlsl','-Fo',o+'.rs'],capture_output=True,text=True).stderr
def one(j):
    (g,gh,ph),ms=j; a=pick(gh+'.'+g); b=pick(ph+'.pixel'); o=O+'/%s_%s'%(ph,gh)
    if not(os.path.exists(a) and os.path.exists(b)): return ms,g,gh,ph,'no file'
    e=rs((a,b),o)
    if not os.path.exists(o+'.rs'): return ms,g,gh,ph,'rs '+e[:120]
    gp='@WORK@/victory-cache/rga/ps%d.gpso'%(4 if outs(b)<=4 else 8)
    r=subprocess.run([RGA,'-s','dx12','-c','gfx1030','--ms-blob' if g=='mesh' else '--vs-blob',a,'--ps-blob',b,'--rs-bin',o+'.rs','--gpso',gp,'-a',o+'.txt'],capture_output=True,timeout=300)
    f=[x for x in glob.glob(O+'/gfx1030_%s_%s*'%(ph,gh)) if 'pixel' in x]
    if not f: return ms,g,gh,ph,'rga: '+r.stdout.decode('latin1').strip().replace('\r\n',' ')[-160:]
    L=open(f[0]).read().splitlines(); v=dict(zip(L[0].split(','),L[1].split(',')))
    return ms,g,gh,ph,'VGPR %3s SGPR %3s scratch %4s isa %6s'%tuple(v[x] for x in('USED_VGPRs','USED_SGPRs','SCRATCH_MEM','ISA_SIZE'))
if __name__=='__main__':
    with ThreadPoolExecutor(16) as x:
        for ms,g,gh,ph,t in x.map(one,T.most_common(N)): print('%6.3f ms %s %s + %s %s | %s | console %s'%(ms/K,g,gh,ph,'OURS ' if pick(ph+'.pixel').startswith(P) else 'trans',t,C.get(ph+'.pixel','-')))
