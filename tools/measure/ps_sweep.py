"""Like profile_sweep.py for pixel programs drawn with a vertex program. (12/24)
usage: py -3 -I ps_sweep.py <victory.log> <saved shaders> <out> [vertex hash]"""
import sys; A=sys.argv[:]; sys.argv=A[:1]+[A[1],A[2],'@WORK@/GTA6/PrivateBuildV6/bin/shader-replace-v7',A[3]]
import os,re,glob,shutil,hashlib,subprocess
sys.path.insert(0,os.path.dirname(os.path.abspath(A[0])))
import ps_rank as R; import profile_sweep_names as N
from concurrent.futures import ThreadPoolExecutor
S,O=A[2],A[3]; VS=A[4] if len(A)>4 else None
pairs={ph:gh for (g,gh,ph),ms in R.T.items() if g=='vertex' and (not VS or gh==VS) and not os.path.exists(R.P+'/'+ph+'.pixel.dxil')}
I=O+'/in'; os.makedirs(I,exist_ok=True)
for ph in pairs:
    if os.path.exists(S+'/%s.pixel.cdxil'%ph): shutil.copy(S+'/%s.pixel.cdxil'%ph,I+'/%s.dxil'%ph)
def trans(p):
    d=O+'/'+p; os.makedirs(d,exist_ok=True); e=dict(os.environ,LARP_TRANSLATE_PROFILE='amd-rdna2',LARP_EMIT_DUMP=d)
    if p!='none': e['LARP_SHADER_PROFILES']='*='+p
    subprocess.run([N.EXE,'translate',I,'--list'],env=e,capture_output=True,timeout=300,cwd=O)
    return [(p,re.search(r'__([0-9a-f]{16})__',f)[1],f) for f in glob.glob(d+'/*_Ps.dxil')]
def reg(j):
    p,h,f=j; a=R.pick(pairs[h]+'.vertex'); o=O+'/%s.%s'%(h,p); e=R.rs((a,f),o)
    if not os.path.exists(o+'.rs'): return h,p,None,e[:120]
    for gp in('@WORK@/victory-cache/rga/ps4.gpso','@WORK@/victory-cache/rga/ps8.gpso','@WORK@/victory-cache/rga/ps0.gpso'):
        r=subprocess.run([R.RGA,'-s','dx12','-c','gfx1030','--vs-blob',a,'--ps-blob',f,'--rs-bin',o+'.rs','--gpso',gp,'-a',o+'.txt'],capture_output=True,timeout=300)
        g=[x for x in glob.glob(O+'/gfx1030_%s.%s_*'%(h,p)) if 'pixel' in x]
        if g: break
    if not g: return h,p,None,r.stdout.decode('latin1').strip().replace('\r\n',' ')[-90:]
    L=open(g[0]).read().splitlines(); v=dict(zip(L[0].split(','),L[1].split(','))); return h,p,int(v['USED_VGPRs']),(int(v['USED_SGPRs']),int(v['ISA_SIZE']))
with ThreadPoolExecutor(6) as x: J=[j for a in x.map(trans,['none']+N.P) for j in a]
K={}
for j in J: K.setdefault((j[1],hashlib.blake2b(open(j[2],'rb').read()).digest()),[]).append(j)
U=[('none' if any(q[0]=='none' for q in a) else a[0][0],a[0][1],a[0][2]) for a in K.values()]; print(len(pairs),'programs',len(J),'made',len(U),'different')
Z={}
with ThreadPoolExecutor(24) as x:
    for h,p,v,w in x.map(reg,U): Z.setdefault(h,[]).append((v is None,v or 0,w[1] if v else 0,p,w))
for h,a in Z.items():
    b=[q for q in a if q[3]=='none'][0]; q=sorted(a)[0]; same=open(glob.glob(O+'/none/*__%s__*'%h)[0],'rb').read()==open(S+'/%s.pixel.dxil'%h,'rb').read()
    print(h,'as in game' if same else 'NOT as in game','now %d %s | best %s %d %s | console %s | all %s'%(b[1],b[4],q[3],q[1],q[4],R.C.get(h+'.pixel','-'),sorted({z[1] for z in a})))
