"""12/26: registers of the costliest pixel programs as a direct-drawing pack has them, each with the vertex or mesh program it ran with on the older path. ps_pack.py <pack> <older path's victory.log> <out dir> [n]"""
import sys,os,re,collections,struct,glob
sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
pack,log,O=sys.argv[1:4]; N=int(sys.argv[4]) if len(sys.argv)>4 else 16; os.makedirs(O+'/dx',exist_ok=True)
src=open('@WORK@/victory-cache/scripts/ps_rank.py').read().split("if __name__=='__main__'")[0]; sys.argv=['ps_rank',log,O+'/dx',O+'/dx',O,str(N)]; exec(src)
f,R=regs.rows(pack); st=collections.Counter(k[1] for k in R); print('stages in the pack',dict(st))
def put(h,kind):
    p=f'{O}/dx/{h}.{kind}.dxil'
    # (Stage 0 of a pack is the form with the quad mask, 2 the usual one: the usual one first. Before 12/26 22:50 this took stage 0.)
    for k in sorted(R,key=lambda k:k[1]==0):
        if k[0]==int(h,16):
            b=regs.code(f,R[k]); i=b.find(b'PSV0'); s=b[i+8+4+24] if i>0 else -1    # PSVRuntimeInfo1's shader stage: 0 pixel, 1 vertex, 13 mesh, 14 amplification
            if {'pixel':0,'vertex':1,'mesh':13}[kind]==s: open(p,'wb').write(b); return True
    return False
def partner(ph):
    """A vertex program whose outputs are what the pixel program takes (RGA takes no mesh programs)."""
    b=parts(f'{O}/dx/{ph}.pixel.dxil')[b'ISG1']; n=struct.unpack_from('<I',b,0)[0]; F=[]
    for k in range(n):
        _,at,ix,sv,ct,reg,mask,_,_,_=struct.unpack_from('<6IBBHI',b,8+32*k); nm=b[at:b.index(b'\0',at)].decode()
        if reg==0xffffffff or nm.upper() in('SV_ISFRONTFACE','SV_PRIMITIVEID','SV_SAMPLEINDEX','SV_COVERAGE','SV_BARYCENTRICS','SV_VIEWID'): continue
        F.append((reg,mask,nm,ix,ct))
    F.sort(); ty={1:'uint',2:'int',3:'float'}
    d=''.join('%s%d f%d : %s%d;'%(ty.get(ct,'float'),bin(m).count('1') if nm.upper()!='SV_POSITION' else 4,k,nm,ix) for k,(r,m,nm,ix,ct) in enumerate(F))
    if not any(x[2].upper()=='SV_POSITION' for x in F): d+='float4 pp : SV_Position;'
    h=f'{O}/dx/{ph}.vs'; open(h+'.hlsl','w').write('struct O{'+d+'}; O main(uint i:SV_VertexID){O o; '+''.join('o.f%d=(%s)i;'%(k,ty.get(x[4],'float')) for k,x in enumerate(F))+('' if 'pp :' not in d else 'o.pp=i;')+' return o;}')
    r=subprocess.run([DXC,'-nologo','-T','vs_6_6','-E','main',h+'.hlsl','-Fo',h+'.dxil'],capture_output=True,text=True); return h+'.dxil' if os.path.exists(h+'.dxil') else r.stderr[:200]
def measure(ph,dx=None,tag=''):
    dx=dx or f'{O}/dx/{ph}.pixel.dxil'; a=partner(ph)
    if not os.path.exists(a): return dict(why='partner '+a)
    o=f'{O}/dx/{ph}{tag}'
    if not os.path.exists(o+'.rs'): regs.rootsig(dx,o)
    if not os.path.exists(o+'.rs'): return dict(why='root signature')
    n=outs(dx)
    for gp in ([4,8,0] if n<=4 else [8,4,0]):
        r=subprocess.run([RGA,'-s','dx12','-c','gfx1030','--vs-blob',a,'--ps-blob',dx,'--rs-bin',o+'.rs','--gpso','@WORK@/victory-cache/rga/ps%d.gpso'%gp,'-a',o+'.txt','--isa',o+'.isa'],capture_output=True,timeout=300)
        g=[x for x in glob.glob(f'{O}/dx/gfx1030_{ph}{tag}_pixel.txt')]
        if g: L=open(g[0]).read().splitlines(); v=dict(zip(L[0].split(','),L[1].split(','))); return dict(v=int(v['USED_VGPRs']),s=int(v['USED_SGPRs']),isa=int(v['ISA_SIZE']),scr=v['SCRATCH_MEM'])
    return dict(why=(r.stdout+r.stderr).decode('latin1').strip().replace('\r\n',' ')[-170:])
if __name__=='__main__':
    best=collections.Counter()
    for (g,gh,ph),ms in T.items(): best[ph]+=ms
    W=lambda v:min(16,512//max(8,(v+7)//8*8))
    for ph,ms in best.most_common(N):
        if not put(ph,'pixel'): print('%.3f ms %s: not in the pack'%(ms/K,ph),flush=True); continue
        r=measure(ph); c=C.get(ph+'.pixel'); cc=c and '%s v%s = %d lanes'%(c[0],c[1],regs.fit(int(c[1]),int(c[0]))[1])
        print('%.3f ms %s | %s | console w%s'%(ms/K,ph,'v%d s%d code %d scratch %s = %d lanes if 64 wide'%(r['v'],r['s'],r['isa'],r['scr'],W(r['v'])*64) if 'v' in r else r,cc),flush=True)
