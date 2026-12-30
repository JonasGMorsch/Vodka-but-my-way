"""Registers of programs under every optimizer profile of the layer, by rga (gfx1030). (12/24)
usage: py -3 -I profile_sweep.py <folder of <hash>.dxil as the title gave them (.cdxil)> <out> [exe]"""
import sys,os,re,glob,subprocess,struct,hashlib
from concurrent.futures import ThreadPoolExecutor
IN,O=sys.argv[1:3]; EXE=sys.argv[3] if len(sys.argv)>3 else '@WORK@/GTA6/PrivateBuildV6/bin/larp-134-v7fin.exe'
RGA='@WORK@/tools/rga/rga.exe'; DXC='C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/dxc.exe'
P='auto standard balanced aggressive nofixed nohoist rematonly balancedremat balancedsinkremat aggressiveremat aggressivesinkremat nohoistremat nofixedremat wideloads balancedwide balancedrematwide balancedsinkrematwide nohoistwide aggressivesinkrematwide looponlydesc looponlydescwide'.split()
def trans(p):
    d=O+'/'+p; os.makedirs(d,exist_ok=True); e=dict(os.environ,LARP_TRANSLATE_PROFILE='amd-rdna2',LARP_EMIT_DUMP=d)
    if p!='none': e['LARP_SHADER_PROFILES']='*='+p
    subprocess.run([EXE,'translate',IN,'--list'],env=e,capture_output=True,timeout=300,cwd=O)
    return [(p,re.search(r'__([0-9a-f]{16})__',f)[1],f) for f in glob.glob(d+'/*_Cs.dxil')]
def rs(d,o):
    b=open(d,'rb').read(); n=struct.unpack_from('<I',b,28)[0]; r=[]
    for i in range(n):
        q=struct.unpack_from('<I',b,32+4*i)[0]
        if b[q:q+4]!=b'PSV0': continue
        q+=8; q+=4+struct.unpack_from('<I',b,q)[0]; c=struct.unpack_from('<I',b,q)[0]; q+=4
        if c: z=struct.unpack_from('<I',b,q)[0]; q+=4; r=[struct.unpack_from('<4I',b,q+z*j) for j in range(c)]
    a=['RootFlags(CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED|SAMPLER_HEAP_DIRECTLY_INDEXED)']; tab=[]
    for t,sp,lo,hi in sorted(r):
        k='unbounded' if hi==0xffffffff else str(hi-lo+1); one=lo==hi
        if t==1: a.append('StaticSampler(s%d,space=%d)'%(lo,sp))
        elif t==2 and one: a.append('CBV(b%d,space=%d)'%(lo,sp))
        elif t in(4,5) and one and sp==1: a.append('SRV(t%d,space=%d)'%(lo,sp))
        elif t in(7,8) and one and sp==1: a.append('UAV(u%d,space=%d)'%(lo,sp))
        else: tab.append('%s(%s%d,space=%d,numDescriptors=%s)'%((('CBV','b') if t==2 else ('SRV','t') if t<6 else ('UAV','u'))+(lo,sp,k)))
    if tab: a.append('DescriptorTable('+','.join(tab)+')')
    open(o+'.hlsl','w').write('#define RS "'+','.join(a)+'"\n')
    e=subprocess.run([DXC,'-nologo','-T','rootsig_1_1','-E','RS',o+'.hlsl','-Fo',o+'.rs'],capture_output=True,text=True).stderr
    return e
def reg(j):
    p,h,f=j; o=O+'/%s.%s'%(h,p); e=rs(f,o)
    if not os.path.exists(o+'.rs'): return h,p,None,e[:100]
    try: r=subprocess.run([RGA,'-s','dx12','-c','gfx1030','--cs-blob',f,'--rs-bin',o+'.rs','-a',o+'.txt'],capture_output=True,timeout=200)
    except subprocess.TimeoutExpired: return h,p,None,'timeout'
    g=glob.glob(O+'/gfx1030_%s.%s_*'%(h,p))
    if not g: return h,p,None,r.stdout.decode('latin1').strip().replace('\r\n',' ')[-110:]
    L=open(g[0]).read().splitlines(); v=dict(zip(L[0].split(','),L[1].split(',')))
    return h,p,int(v['USED_VGPRs']),(int(v['USED_SGPRs']),int(v['SCRATCH_MEM']),int(v['ISA_SIZE']))
if __name__=='__main__':
    os.makedirs(O,exist_ok=True); R={}
    with ThreadPoolExecutor(6) as x: J=[j for a in x.map(trans,['none']+P) for j in a]
    K={}
    for j in J: K.setdefault((j[1],hashlib.blake2b(open(j[2],'rb').read()).digest()),[]).append(j)
    U=[('none' if any(q[0]=='none' for q in a) else a[0][0],a[0][1],a[0][2]) for a in K.values()]; print(len(J),'made,',len(U),'different')
    with ThreadPoolExecutor(32) as x:
        for h,p,v,w in x.map(reg,U): R.setdefault(h,[]).append((v is None,w[1] if v else 0,v or 0,w[2] if v else 0,p,w))
    for h,a in R.items():
        base=[q for q in a if q[4]=='none'][0]; W=lambda v:min(16,1024//(-(-max(v,1)//8)*8)); q=sorted(a)[0]
        print(h,'now VGPR %3d (%2d waves) %s | best %-24s %3d (%2d waves) %s%s'%(base[2],W(base[2]),base[5],q[4],q[2],W(q[2]),q[5],'  <== more waves' if W(q[2])>W(base[2]) and not q[0] else ''))
