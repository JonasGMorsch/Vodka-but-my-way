"""CPU of the game by whose code runs (12/25), share of samples and ms a frame if the untraced CPU ms a frame is given. usage: pack_modules.py <pack> [CPU ms a frame]"""
import sys,pickle,re,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); F,st=D['F'],D['st']; T=float(sys.argv[2]) if len(sys.argv)>2 else 100
def m(f):
    if f.startswith('larp-134'): return 'ours, patched game functions' if 'title_opt' in f else 'ours, sound (Opus)' if re.search(r'opus|celt|silk',f) else 'ours'
    if f.startswith('"Unknown"') or f.startswith('larp-image'): return "the game's own code"
    x=f.split('!')[0].lower()
    return {'ntoskrnl.exe':'Windows','ntdll.dll':'Windows','kernelbase.dll':'Windows','hal.dll':'Windows','win32kbase.sys':'Windows','vcruntime140.dll':'memory copies','amdxc64.dll':'AMD driver','amdkmdag.sys':'AMD driver','d3d12core.dll':'Direct3D'}.get(x,'other')
M=[m(f) for f in F]; C=Co.Counter(); n=0
for k in D['sm']:
    v=st.get(k)
    if v: C[M[v[0]]]+=1; n+=1
print(sys.argv[1].split('/')[-1]); [print('  %5.1f  %s'%(T*c/n,k)) for k,c in C.most_common()]
