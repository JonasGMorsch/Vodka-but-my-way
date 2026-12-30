"""12/29: FSR's first pass looks for the nearest of 3x3 places half a pixel apart in the small depth picture: 9 reads, but at 2 to 1 only four texels, a square. One gather
reads them. The place first come to wins among equals, as in AMD's order; at the picture's edge, or where the nine are not such a square, AMD's own way is gone."""
import re
import fsr_share
def gather(t):
    pre,rest=t.split('define void',1); body,tail=rest.split('\n}',1); L=body.split('\n')
    D={}; at={}
    for i,l in enumerate(L):
        m=re.match(r'\s+(%\S+) = (.*)',l)
        if m: D[m.group(1)]=re.sub(r'\s*;.*$','',m.group(2)); at[m.group(1)]=i
    depth=re.search(r'(%\S+) = call %dx\.types\.Handle @dx\.op\.createHandle\(i32 57, i8 0, i32 3, i32 2,',body).group(1); smp=re.search(r'(%\S+) = call %dx\.types\.Handle @dx\.op\.createHandle\(i32 57, i8 3,',body).group(1)
    loads=[v for v in D if 'textureLoad.f32(i32 66, %%dx.types.Handle %s,'%depth in D[v]]; assert len(loads)==36,len(loads)
    xy=lambda v:re.search(r'i32 0, i32 (\S+), i32 (\S+), i32 undef',D[v]).groups()
    for g in range(3,-1,-1):
        ls=loads[9*g:9*g+9]; C=xy(ls[0]); l_=xy(ls[1]); r_=xy(ls[8]); X,Y=(l_[0],C[0],r_[0]),(l_[1],C[1],r_[1])
        assert [xy(v) for v in ls]==[C]+[(X[i],Y[j]) for i in range(3) for j in range(3) if (i,j)!=(1,1)] or [xy(v) for v in ls]==[C,(X[0],Y[0]),(X[0],Y[1]),(X[0],Y[2]),(X[1],Y[0]),(X[1],Y[2]),(X[2],Y[0]),(X[2],Y[1]),(X[2],Y[2])]
        a=at[ls[0]]; b=next(i for i in range(at[ls[8]],len(L)) if re.search(r'textureLoad\.f32\(',L[i]) and i>at[ls[8]]); gx,gy=xy(re.match(r'\s+(%\S+) = ',L[b]).group(1))
        dep=set(ls); own=[]; both=[]
        for l in L[a:b]:
            m=re.match(r'\s+(%\S+) = (.*)',l)
            if m and (m.group(1) in dep or any(x in dep for x in re.findall(r'%[\w.]+',m.group(2)))): dep.add(m.group(1)); own.append(l)
            else: both.append(l)
        assert gx in dep and gy in dep
        used=[l for i,l in enumerate(L) if not a<=i<b and any(re.search(re.escape(x)+r'(?![\w.])',l) for x in dep)]; assert len(used)==1,used
        p='%%g%d'%g; q=lambda s:p+s
        N=['  %s = %s'%(q(n),s) for n,s in [
            ('dim','call %%dx.types.Dimensions @dx.op.getDimensions(i32 72, %%dx.types.Handle %s, i32 0)'%depth),('w','extractvalue %%dx.types.Dimensions %s, 0'%q('dim')),('h','extractvalue %%dx.types.Dimensions %s, 1'%q('dim')),
            ('ex','sub i32 %s, %s'%(X[2],X[0])),('ey','sub i32 %s, %s'%(Y[2],Y[0])),('sx','icmp eq i32 %s, 1'%q('ex')),('sy','icmp eq i32 %s, 1'%q('ey')),
            ('ix','icmp ult i32 %s, %s'%(X[2],q('w'))),('iy','icmp ult i32 %s, %s'%(Y[2],q('h'))),('jx','icmp sgt i32 %s, -1'%X[0]),('jy','icmp sgt i32 %s, -1'%Y[0]),
            ('a1','and i1 %s, %s'%(q('sx'),q('sy'))),('a2','and i1 %s, %s'%(q('ix'),q('iy'))),('a3','and i1 %s, %s'%(q('jx'),q('jy'))),('a4','and i1 %s, %s'%(q('a1'),q('a2'))),('ok','and i1 %s, %s'%(q('a4'),q('a3')))]]
        N+=['  br i1 %s, label %%square%d, label %%nine%d'%(q('ok'),g,g),'','square%d:'%g]
        i1=lambda c,x,y:'select i1 %s, i1 %s, i1 %s'%(c,x,y); f=lambda c,x,y:'select i1 %s, float %s, float %s'%(c,x,y)
        S=[('fw','uitofp i32 %s to float'%q('w')),('fh','uitofp i32 %s to float'%q('h')),('fx','uitofp i32 %s to float'%X[2]),('fy','uitofp i32 %s to float'%Y[2]),('u','fdiv fast float %s, %s'%(q('fx'),q('fw'))),('v','fdiv fast float %s, %s'%(q('fy'),q('fh'))),
            ('t','call %%dx.types.ResRet.f32 @dx.op.textureGather.f32(i32 73, %%dx.types.Handle %s, %%dx.types.Handle %s, float %s, float %s, float undef, float undef, i32 0, i32 0, i32 0)'%(depth,smp,q('u'),q('v'))),
            ('LR','extractvalue %%dx.types.ResRet.f32 %s, 0'%q('t')),('RR','extractvalue %%dx.types.ResRet.f32 %s, 1'%q('t')),('RL','extractvalue %%dx.types.ResRet.f32 %s, 2'%q('t')),('LL','extractvalue %%dx.types.ResRet.f32 %s, 3'%q('t')),
            # (the middle one is the right column, the lower row)
            ('cx','icmp ne i32 %s, %s'%(X[1],X[0])),('cy','icmp ne i32 %s, %s'%(Y[1],Y[0])),('ny','xor i1 %s, true'%q('cy')),('nx','xor i1 %s, true'%q('cx')),
            ('r2',i1(q('cx'),'false',q('ny'))),('r4',i1(q('cx'),q('ny'),'true')),
            ('m0',f(q('cx'),q('RL'),q('LL'))),('m1',f(q('cx'),q('RR'),q('LR'))),('s1',f(q('cy'),q('m1'),q('m0'))),('s2',f(q('r2'),q('LR'),q('LL'))),('s3',f(q('cx'),q('LR'),q('RL'))),('s4',f(q('r4'),q('RR'),q('RL'))),
            ('b2','fcmp fast ogt float %s, %s'%(q('s2'),q('s1'))),('v2',f(q('b2'),q('s2'),q('s1'))),('x2',i1(q('b2'),'false',q('cx'))),('y2',i1(q('b2'),q('r2'),q('cy'))),
            ('b3','fcmp fast ogt float %s, %s'%(q('s3'),q('v2'))),('v3',f(q('b3'),q('s3'),q('v2'))),('x3',i1(q('b3'),q('nx'),q('x2'))),('y3',i1(q('b3'),q('cx'),q('y2'))),
            ('b4','fcmp fast ogt float %s, %s'%(q('s4'),q('v3'))),('x4',i1(q('b4'),'true',q('x3'))),('y4',i1(q('b4'),q('r4'),q('y3'))),
            ('X','select i1 %s, i32 %s, i32 %s'%(q('x4'),X[2],X[0])),('Y','select i1 %s, i32 %s, i32 %s'%(q('y4'),Y[2],Y[0]))]
        N+=['  %s = %s'%(q(n),s) for n,s in S]+['  br label %%found%d'%g,'','nine%d:'%g]+own+['  br label %%found%d'%g,'','found%d:'%g,'  %s = phi i32 [ %s, %%square%d ], [ %s, %%nine%d ]'%(q('PX'),q('X'),g,gx,g),'  %s = phi i32 [ %s, %%square%d ], [ %s, %%nine%d ]'%(q('PY'),q('Y'),g,gy,g)]
        L[b]=L[b].replace('i32 0, i32 %s, i32 %s,'%(gx,gy),'i32 0, i32 %s, i32 %s,'%(q('PX'),q('PY')))
        # whoever came from this block comes from where the ways meet
        k=a
        while k>=0 and not re.match(r'; <label>:(\d+)|([\w.]+):(\s|$)',L[k]): k-=1
        m=re.match(r'; <label>:(\d+)|([\w.]+):',L[k]) if k>=0 else None; B='%'+(m.group(1) or m.group(2)) if m else '%0'
        L=[re.sub(r'(\[ [^,\]]+, )%s \]'%re.escape(B),r'\1%%found%d ]'%g,l) for l in L[:a]]+both+N+[re.sub(r'(\[ [^,\]]+, )%s \]'%re.escape(B),r'\1%%found%d ]'%g,l) for l in L[b:]]
        at={re.match(r'\s+(%\S+) = ',l).group(1):i for i,l in enumerate(L) if re.match(r'\s+(%\S+) = ',l)}
    t=pre+'define void'+'\n'.join(L)+'\n}'+tail
    t=t.replace('%dx.types.Handle = type { i8* }','%dx.types.Handle = type { i8* }\n%dx.types.Dimensions = type { i32, i32, i32, i32 }')
    t=re.sub(r'(?m)^(declare %dx\.types\.ResRet\.f32 @dx\.op\.textureLoad\.f32\(.*\) (#\d+))$',r'\1\n\ndeclare %dx.types.Dimensions @dx.op.getDimensions(i32, %dx.types.Handle, i32) \2\n\ndeclare %dx.types.ResRet.f32 @dx.op.textureGather.f32(i32, %dx.types.Handle, %dx.types.Handle, float, float, float, float, i32, i32, i32) \2',t)
    return fsr_share.named(t)
