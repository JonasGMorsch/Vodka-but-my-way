"""12/27: pairs made up here, before and after pack_values.py, for the test that draws both (render/packed.rs, HUSTLER_PACKED_TRY). usage: pack_try.py <folder>"""
import sys,os,subprocess,random
O=sys.argv[1]; os.makedirs(O,exist_ok=True); sys.argv=['x',O]
import pack_values as P
DXC=r'C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/dxc.exe'
def build(prof,src,out):
    open(out+'.hlsl','w').write(src); r=subprocess.run([DXC,'-nologo','-T',prof,'-E','main',out+'.hlsl','-Fo',out+'.dxil'],capture_output=True,text=True)
    if r.returncode: raise SystemExit(r.stderr)
    return subprocess.run([P.DX,'-dumpbin',(out+'.dxil').replace('/','\\')],capture_output=True,text=True).stdout
for n in range(12):
    R=random.Random(n); V=[]
    for i in range(R.randint(6,13)): V.append((i,R.choice(['float','float','float','nointerpolation float','nointerpolation uint','noperspective float']),R.randint(1,4)))
    decl=' '.join('%s%d v%d : TEXCOORD%d;'%(k,w,i,i) for i,k,w in V)
    ms='struct V{ %s float4 at : SV_Position; };\n[outputtopology("triangle")][numthreads(128,1,1)] void main(uint i : SV_GroupIndex, uint g : SV_GroupID, out vertices V v[81], out indices uint3 t[128]){ SetMeshOutputCounts(81,128); uint q=i/2,a=q/8*9+q%%8; t[i]=i&1?uint3(a+1,a+10,a+9):uint3(a,a+1,a+9); if(i<81){ float2 p=float2(g%%16,g/16)*8+float2(i%%9,i/9); v[i].at=float4((p.x/64-1)*2,(1-p.y/64)*2,0.5,2); %s } }'%(decl,' '.join('v[i].v%d=(%s%d)(float4(p,g,i)*%d+%d);'%(i,'uint' if 'uint' in k else 'float',w,i+1,i) for i,k,w in V))
    use=[]
    for i,k,w in V:
        if R.random()<.12: continue
        c=''.join(sorted(R.sample('xyzw'[:w],R.randint(1,w)),key='xyzw'.index)); use.append('o.t[%d] += float4(%s) * %.3f;'%(i%6,','.join('v.v%d.%s'%(i,c[j%len(c)]) for j in range(4)),0.001*(i+3)))
    ps='struct V{ %s float4 at : SV_Position; }; struct O{ float4 t[6] : SV_Target; }; O main(V v, bool f : SV_IsFrontFace){ O o=(O)0; %s o.t[0].w += f ? 0.25 : 0.5; o.t[1].z += frac(v.at.x*0.01); return o; }'%(decl,' '.join(use))
    a='%s/%d'%(O,n); mt,pt=build('ms_6_5',ms,a+'.was.ms'),build('ps_6_5',ps,a+'.was.ps'); old,new,r=P.convert(mt,pt)
    if not r: print(n,old,'->',new,'as few'); [os.remove(a+'.was.%s.dxil'%k) for k in('ms','ps')]; continue
    why=P.check(mt,pt,*r); print(n,old,'->',new,why or 'fine'); [open('%s.is.%s.dxil'%(a,k),'wb').write(P.made(t)) for k,t in zip(('ms','ps'),r)]
