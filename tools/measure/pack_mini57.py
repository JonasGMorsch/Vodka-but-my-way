"""12/27: the pack's two-tool recipe on only the pipelines that matter: the compute programs V7's tool refuses, the two sun-tile ones and 40 drawing pipelines."""
import struct,os,subprocess,re,sys,shutil,time
P='@WORK@/victory-cache/rga/packtest/'; N='@WORK@/to-team/vodka-v7-rdna3-20261227/bin/'; L='@WORK@/GTA6/PrivateBuildV6/cache/pipelines/'
b=open(L+'created-pipelines.bin','rb').read(); assert b[:8]==b'VICPSOS1'; at=8; rec=[]
while at+4<=len(b):
    n=struct.unpack_from('<I',b,at)[0]
    if at+4+n>len(b): break
    rec.append(b[at+4:at+4+n]); at+=4+n
prog=lambda r:[(r[1+9*i],struct.unpack_from('<Q',r,2+9*i)[0]) for i in range(r[0])]
def folder(name,keep):
    d=P+name; os.makedirs(d,exist_ok=True); open(d+'/created-pipelines.bin','wb').write(b'VICPSOS1'+b''.join(struct.pack('<I',len(r))+r for r in keep))
    if not os.path.exists(d+'/created-shaders.bin'): os.link(L+'created-shaders.bin',d+'/created-shaders.bin')
    return d
env={k:v for k,v in os.environ.items() if not k.startswith('LARP_')}; env.update(LARP_AMD_FAST_FP='1',LARP_KILLS_GO_ON='all',RUST_LOG='error',MAKE_PACK_NAMES='1')
plain='f22a76fcb967ee59,36f04a4ed0ad1d9b,940c2635dc1312f4,a25ed0e3d4d521ba,3592426e3e9142d8,b1317a69b11072be'
def run(exe,args,**more):
    t=time.time(); r=subprocess.run([N+exe,'--card','rdna3','--threads','2',*args],env={**env,**more},capture_output=True,text=True,encoding='utf-8',errors='replace'); o=r.stdout+r.stderr
    print('\n%s: exit %d, %.0f s'%(exe,r.returncode,time.time()-t)); print('\n'.join(l[:170] for l in o.splitlines() if re.search(r'failed$|failed \d|programs,|written by hand:|chosen|programs that stay|sets of',l))); return o
def rows(p):
    f=open(p,'rb'); h=f.read(16); n=struct.unpack_from('<I',h,8)[0]; return {(struct.unpack_from('<Q',r,0)[0],r[8]):struct.unpack_from('<I',r,12)[0] for r in (f.read(56) for _ in range(n)) if r[9]==0}
if sys.argv[1]=='names':
    c={}; [c.setdefault(prog(r)[0],r) for r in rec if r[0]==1]; print(len(rec),'pipelines',len(c),'compute')
    o=run('make-pack.exe',[folder('m-all',c.values()),P+'m-all.pack']); bad=sorted(set(re.findall(r'FAILED \w+ ([0-9a-f]{16})',o))); open(P+'refused.txt','w').write('\n'.join(bad)); print(len(bad),'refused by the V7 tool'); [os.remove(P+'m-all'+x) for x in ('.pack','.pipelines') if os.path.exists(P+'m-all'+x)]
else:
    bad={int(x,16) for x in open(P+'refused.txt').read().split()}; sun={0x2f03a2df10503cef,0x9991e29feaa26e3e}
    keep=[r for r in rec if r[0]==1 and prog(r)[0][1] in bad|sun]; draws=[r for r in rec if r[0]>1]; keep+=draws[::max(1,len(draws)//40)]
    d=folder('m-57',keep); print(len(keep),'pipelines')
    run('make-pack-base.exe',['--choice',N+'amd-choice.txt',d,P+'m-base.pack'])
    run('make-pack.exe',['--over',P+'m-base.pack','--choice',N+'choice-v7.txt','--written',N+'shader-replace-v7','--without','depth_of_field,vignette',d+'/created-shaders.bin',P+'m-render.pack'],MAKE_PACK_NOT_WRITTEN=plain)
    open(P+'m-sun.txt','w').write('2f03a2df10503cef 3\n9991e29feaa26e3e 3\n')
    run('make-pack.exe',['--over',P+'m-render.pack','--choice',P+'m-sun.txt','--apart',P+'m-sun',d+'/created-shaders.bin',P+'m-none.pack'],LARP_PROMOTE_BINDINGS='0')
    a=rows(P+'m-render.pack'); miss=[h for h in bad if (h,3) not in a]; print('\nin the finished pack: %d of %d refused programs, missing %s'%(len(bad)-len(miss),len(bad),['%016x'%h for h in miss])); print('programs in it:',len(a),'| sun-tiles:',sorted(os.listdir(P+'m-sun')))
