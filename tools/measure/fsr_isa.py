"""12/29: what the driver's compiler makes of FSR's programs. usage: fsr_isa.py <folder of .dxil> <out folder>   (root signatures from fsr/own)"""
import sys,os,glob,subprocess,concurrent.futures as cf,re
R=r"@WORK@\tools\rga\rga.exe"; O=sys.argv[2]; os.makedirs(O,exist_ok=True)
def one(f):
    h=os.path.basename(f)[:16]; r=subprocess.run([R,'-s','dx12','-c','gfx1030','--cs-blob',f,'--rs-bin','@WORK@/victory-cache/fsr/own/%s.rs'%h,'-a','%s/%s.txt'%(O,h),'--isa','%s/%s.isa'%(O,h)],capture_output=True,text=True,errors='replace')
    g=glob.glob('%s/*%s*.txt'%(O,h)); i=glob.glob('%s/*%s*.isa'%(O,h)) or [x for x in glob.glob('%s/*%s*'%(O,h)) if not x.endswith('.txt')]
    if not g: return h,'failed '+(r.stdout+r.stderr)[-300:],''
    L=open(g[0]).read().splitlines(); v=dict(zip(L[0].split(','),L[1].split(','))); t=open(i[0],errors='replace').read() if i else ''
    c=lambda p:len(re.findall(p,t))
    return h,v,'code %d: dot %d movrel %d buffer_load %d store %d scratch %d waitcnt %d literal-dots %d branches %d'%(len(t.splitlines()),c(r'\bv_dot'),c('v_movrel|s_movrel'),c('buffer_load'),c('buffer_store'),c('scratch_'),c('s_waitcnt '),c(r'v_dot.*0x'),c('s_cbranch'))
with cf.ThreadPoolExecutor(16) as p:
    for h,v,c in p.map(one,sorted(glob.glob(sys.argv[1]+'/*.dxil'),key=lambda f:-os.path.getsize(f))):
        print(h,{k.strip():x for k,x in v.items() if re.search('VGPR|SGPR|SCRATCH|WAVE|ISA_SIZE',k,re.I)} if isinstance(v,dict) else v,c)
