"""12/26: why does AMD's compiler refuse a program? usage: rga_why.py <hash> ... (idle priority, no card needed)"""
import sys,os,subprocess,re
src=open('@WORK@/victory-cache/scripts/spill_rank_direct.py').read()
O='@WORK@/victory-cache/rga/why'; sys.argv=['x','NUL','@WORK@/victory-cache/shaders-v7','@WORK@/GTA6/PrivateBuildV6/bin/shader-replace-v7',O]+sys.argv[1:]
hs=sys.argv[5:]; g={}
exec(re.search(r"DXC=.*?(?=def one)",src,re.S).group(0),dict(os=os,subprocess=subprocess),g) if 0 else None
ns=dict(os=os,subprocess=subprocess); exec(re.search(r"DXC=.*?(?=def one)",src,re.S).group(0),ns)
for h in hs:
    n=h+'.compute'; p=sys.argv[3]+'/'+n+'.dxil'
    if os.path.exists(p): d=p; w='hand'
    else: d=sys.argv[2]+'/'+n+'.dxil'; w='trans'
    o=O+'/'+n; print('==',h,w,os.path.getsize(d),'rootsig err:',ns['rootsig'](d,o)[:300]); print(open(o+'.hlsl').read()[:900])
    r=subprocess.run(['@WORK@/tools/rga/rga.exe','-v','-s','dx12','-c','gfx1030','--cs-blob',d,'--rs-bin',o+'.rs','-a',o+'.txt','--session-metadata',o+'.xml'],capture_output=True,timeout=170,creationflags=0x40)
    print('exit',r.returncode,(r.stdout+r.stderr).decode('latin1')[-2500:])
