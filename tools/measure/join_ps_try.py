"""12/27: what the joined form of the busiest pixel programs costs: both forms with their mesh programs through rga. usage: join_ps_try.py <pack> <list.txt> [pairs=12]"""
import sys,re,os,subprocess,struct,collections as C,concurrent.futures as F
import regs,why_split,join_ms,join_ps,dxasm
PACK=sys.argv[1]; f,rows=regs.rows(PACK); raw=open(PACK,'rb'); O='@WORK@/victory-cache/rga/join/try'; os.makedirs(O,exist_ok=True)
DX=join_ms.DX; RGA='@WORK@/tools/rga/rga.exe'; RGA2=r'D:\Tools\RadeonDeveloperToolSuite\RadeonDeveloperToolSuite-2026-10-02-1872\rga.exe'; RGA=RGA2 if os.path.exists(RGA2) else RGA
def binds(h,st): e=rows[h,st,0]; raw.seek(e[0]); return why_split.parse(raw.read(e[2]))
def text(b,p): open(p,'wb').write(b); return subprocess.run([DX,'-dumpbin',p.replace('/','\\')],capture_output=True,text=True,errors='replace').stdout
n=C.Counter(re.search(r'ms=(\w+) ps=(\w+)',l).groups() for l in open(sys.argv[2],encoding='utf8',errors='replace') if ' mesh at ' in l and ' ps=' in l); seen=set(); top=[]
for (m,p),c in n.most_common():
    if p not in seen: seen.add(p); top.append((m,p,sum(v for (a,b),v in n.items() if b==p)))
top=sorted(top,key=lambda x:-x[2])[:int(sys.argv[3]) if len(sys.argv)>3 else 12]
import threading; LK=threading.Lock()
def made(t):
    with LK:
        try: return dxasm.sign(dxasm.assemble(t))
        except SystemExit as e:
            q=re.search(r'Flags declared=(\d+), actual=(\d+)',str(e))
            if not q: raise
            return dxasm.sign(dxasm.assemble(t.replace('i64 '+q[1],'i64 '+q[2])))
def outs(b): t=text(b,O+'/o%d.dxil'%threading.get_ident()); return t.count('; SV_Target ')
def rs(files,o):
    r=set()
    for d in files:
        b=open(d,'rb').read(); k=struct.unpack_from('<I',b,28)[0]
        for i in range(k):
            q=struct.unpack_from('<I',b,32+4*i)[0]
            if b[q:q+4]!=b'PSV0': continue
            q+=8; q+=4+struct.unpack_from('<I',b,q)[0]; c=struct.unpack_from('<I',b,q)[0]; q+=4
            if c: z=struct.unpack_from('<I',b,q)[0]; q+=4; r|={struct.unpack_from('<4I',b,q+z*j) for j in range(c)}
    a=['RootFlags(CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED|SAMPLER_HEAP_DIRECTLY_INDEXED)']
    for t,sp,lo,hi in sorted(r):
        if t==1: a.append('StaticSampler(s%d,space=%d)'%(lo,sp))
        elif t==2: a.append('CBV(b%d,space=%d)'%(lo,sp))
        elif t in(4,5) and sp in(1,3): a.append('SRV(t%d,space=%d)'%(lo,sp))
        elif t in(7,8) and sp==1: a.append('UAV(u%d,space=%d)'%(lo,sp))
        else: a.append('DescriptorTable(%s%d,space=%d,numDescriptors=%d))'%(('SRV(t' if t<6 else 'UAV(u'),lo,sp,hi-lo+1))
    open(o+'.hlsl','w').write('#define RS "'+','.join(a)+'"\n'); return subprocess.run([r'C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/dxc.exe','-nologo','-T','rootsig_1_1','-E','RS',o+'.hlsl','-Fo',o+'.rs'],capture_output=True,text=True).stderr
def partner(ps,o):
    """A vertex program whose outputs are what the pixel program takes (ps_pack.py; the analyzer takes no mesh programs with this driver)."""
    c=open(ps,'rb').read(); n=struct.unpack_from('<I',c,28)[0]; b=None
    for i in range(n):
        q=struct.unpack_from('<I',c,32+4*i)[0]
        if c[q:q+4]==b'ISG1': b=c[q+8:q+8+struct.unpack_from('<I',c,q+4)[0]]
    X=[];ty={1:'uint',2:'int',3:'float'}
    for k in range(struct.unpack_from('<I',b,0)[0]):
        _,at,ix,sv,ct,reg,mask,_,_,_=struct.unpack_from('<6IBBHI',b,8+32*k); nm=b[at:b.index(b'\0',at)].decode()
        if reg==0xffffffff or nm.upper() in('SV_ISFRONTFACE','SV_PRIMITIVEID','SV_SAMPLEINDEX','SV_COVERAGE','SV_BARYCENTRICS','SV_VIEWID'): continue
        X.append((reg,mask,nm,ix,ct))
    X.sort(); d=''.join('%s%s%d f%d : %s%d;'%('nointerpolation ' if ct!=3 else '',ty.get(ct,'float'),4 if nm.upper()=='SV_POSITION' else bin(m).count('1'),k,nm,ix) for k,(r,m,nm,ix,ct) in enumerate(X))
    if not any(x[2].upper()=='SV_POSITION' for x in X): d+='float4 pp : SV_Position;'
    open(o+'.vs.hlsl','w').write('struct O{'+d+'}; O main(uint i:SV_VertexID){O o; '+''.join('o.f%d=(%s)i;'%(k,ty.get(x[4],'float')) for k,x in enumerate(X))+('o.pp=i;' if 'pp :' in d else '')+' return o;}')
    r=subprocess.run([r'C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/dxc.exe','-nologo','-T','vs_6_6','-E','main',o+'.vs.hlsl','-Fo',o+'.vs.dxil'],capture_output=True,text=True)
    return r.stderr
def rga(ps,tag):
    o=O+'/'+tag; e=rs([ps],o) or partner(ps,o)
    if e and not os.path.exists(o+'.vs.dxil'): return None,e[:200]
    why=''
    for gp in((4,8,0) if outs(open(ps,'rb').read())//2<=4 else (8,4,0)):
        for x in os.listdir(O):
            if x.startswith('gfx1030_'+tag): os.remove(O+'/'+x)
        r=subprocess.run([RGA,'-s','dx12','-c','gfx1030','--rs-bin',o+'.rs','--gpso','@WORK@/victory-cache/rga/ps%d.gpso'%gp,'-a',o+'.txt','--isa',o+'.isa','--vs-blob',o+'.vs.dxil','--ps-blob',ps],capture_output=True); G={}
        for x in os.listdir(O):
            if not x.startswith('gfx1030_'+tag) or 'pixel' not in x: continue
            t=open(O+'/'+x,errors='replace').read()
            if x.endswith('.txt'): L=t.splitlines(); G['ps']=dict(zip(L[0].split(','),L[1].split(',')))
            else: G['isa']=C.Counter('smem' if re.match(r's_(buffer_)?load',w) else 'vmem' if w.startswith(('buffer_','tbuffer')) else 'mimg' if w.startswith('image') else 'waterfall' if 'readfirstlane' in w else 'valu' if w.startswith('v_') else 'salu' for w in re.findall(r'^\s+([a-z]+_\w+)',t,re.M))
        if 'ps' in G: return G,''
        why=(r.stdout+r.stderr).decode('latin1').strip().replace('\r\n',' ')[-250:]
    return None,why
def one(x):
    m,p,c=x; q=binds(int(p,16),2); cbs={b for b,s,e in q['cb'] if s>=1}; sv={t for t,s,e,_ in q['rs'] if s>=1 and t<248}|{t for t in q['roots'][1] if t<128}
    try:
        pt=text(regs.code(open(PACK,'rb'),rows[int(p,16),2,0]),O+'/'+p+'.was.dxil'); mk=next(k for k in ((int(m,16),4,0),)); mt=text(regs.code(open(PACK,'rb'),rows[mk]),O+'/'+m+'.was.dxil')
        jt,lay,row=join_ms.join(mt); a=O+'/'+m+p; open(a+'.jm.dxil','wb').write(made(jt))
        po,pl=join_ps.join(pt,cbs,sv); open(a+'.jp.ll','w').write(po); open(a+'.jp.dxil','wb').write(made(po))
        mo=join_ps.mesh(jt,row); open(a+'.jm2.ll','w').write(mo); open(a+'.jm2.dxil','wb').write(made(mo))
    except (join_ms.No,join_ps.No,SystemExit,AssertionError) as e: return x,None,str(e)[:300]
    A=rga(O+'/'+p+'.was.dxil',p+'a'); B=rga(a+'.jp.dxil',p+'b'); return x,(A,B,len(pl)),''
if __name__=='__main__':
    with F.ThreadPoolExecutor(12) as ex:
        for (m,p,c),r,why in ex.map(one,top):
            if not r: print(c,m,p,'NO:',why); continue
            (A,ea),(B,eb),k=r
            if not A or not B or 'ps' not in A or 'ps' not in B: print(c,m,p,'rga:',ea[-120:] if not A or 'ps' not in A else eb[-200:]); continue
            s=lambda g:'vgpr %s sgpr %s size %s %s'%(g['ps'].get('USED_VGPRs'),g['ps'].get('USED_SGPRs'),g['ps'].get('ISA_SIZE'),dict(g.get('isa',{})))
            print('%4d draws ps %s, %d in the row\n   now    %s\n   joined %s'%(c,p,k,s(A),s(B)))
