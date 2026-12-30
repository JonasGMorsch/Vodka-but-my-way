"""12/26: DXIL text: WaveActiveBitOr(x) as a loop that needs no vector register: the first lane with bits not yet collected is read, until no lane has any. (wave32)
or_loop.py <in.ll> <out.ll>"""
import re,sys
def change(t):
    L=t.split('\n'); out=[]; block='0'; ren={}; n=0; fn=False; attr=None
    for l in L:
        if l.startswith('define '): fn=True; block='0'; ren={}; start=len(out)
        m=re.match(r'; <label>:(\d+)',l)
        if m: block=m[1]
        m=re.match(r'  (%\S+) = call i32 @dx\.op\.waveActiveBit\.i32\(i32 120, i32 (%?-?\w+), i8 1\)',l)
        if fn and m:
            r,x=m[1],m[2]; p=f'wo{n}_'; n+=1; at=ren.get(block,block)
            out+=[f'  br label %{p}head','',f'{p}head:',f'  %{p}acc = phi i32 [ 0, %{at} ], [ %{p}next, %{p}body ]',f'  %{p}not = xor i32 %{p}acc, -1',f'  %{p}rest = and i32 {x}, %{p}not',f'  %{p}c = icmp ne i32 %{p}rest, 0',
              f'  %{p}b = call %dx.types.fouri32 @dx.op.waveActiveBallot(i32 116, i1 %{p}c)',f'  %{p}b0 = extractvalue %dx.types.fouri32 %{p}b, 0',f'  %{p}z = icmp eq i32 %{p}b0, 0',f'  br i1 %{p}z, label %{p}tail, label %{p}body','',
              f'{p}body:',f'  %{p}l = call i32 @dx.op.unaryBits.i32(i32 32, i32 %{p}b0)',f'  %{p}v = call i32 @dx.op.waveReadLaneAt.i32(i32 117, i32 {x}, i32 %{p}l)',f'  %{p}next = or i32 %{p}acc, %{p}v',f'  br label %{p}head','',f'{p}tail:',f'  {r} = phi i32 [ %{p}acc, %{p}head ]']
            ren[block]=p+'tail'; continue
        if fn and l.startswith('}'):
            fn=False
            for i in range(start,len(out)):
                if ' = phi ' in out[i] and '%wo' not in out[i].split('=')[0]: out[i]=re.sub(r', %(\d+) \]',lambda m:', %'+ren.get(m[1],m[1])+' ]',out[i])
        out.append(l)
    t='\n'.join(out)
    if n:
        wo=re.search(r'declare i32 @dx\.op\.waveActiveBit\.i32\(i32, i32, i8\) (#\d+)',t); at=wo[1]
        rn=re.search(r'declare i32 @dx\.op\.unaryBits\.i32\(i32, i32\) (#\d+)',t)
        if '%dx.types.fouri32 = type' not in t: t=t.replace('\n%dx.types.Handle = type','\n%dx.types.fouri32 = type { i32, i32, i32, i32 }\n%dx.types.Handle = type',1)
        add=''
        if 'declare %dx.types.fouri32 @dx.op.waveActiveBallot' not in t: add+=f'declare %dx.types.fouri32 @dx.op.waveActiveBallot(i32, i1) {at}\n\n'
        if 'declare i32 @dx.op.waveReadLaneAt.i32' not in t: add+=f'declare i32 @dx.op.waveReadLaneAt.i32(i32, i32, i32) {at}\n\n'
        if not rn: add+=f'declare i32 @dx.op.unaryBits.i32(i32, i32) #0\n\n'
        t=t.replace(wo[0],add+wo[0],1)
        if not re.search(r'call i32 @dx\.op\.waveActiveBit\.',t): t=t.replace(wo[0],'',1)
    return t,n
if __name__=='__main__': t,n=change(open(sys.argv[1],encoding='utf-8',errors='replace').read()); open(sys.argv[2],'w',encoding='utf-8').write(t); print(n,'wave ORs')
