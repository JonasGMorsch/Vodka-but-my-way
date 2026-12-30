"""12/27: the joined form of mesh programs: many draws in one call (RUN_LOG 12/27 04:35). A draw's own values stand in a row; a group finds its draw by its number.
usage: join_ms.py <pack> <out.runs> [hash…]      (all mesh programs without hashes, those fitted to a pixel program (form 2) under their key; N=34 at once, idle priority)
A run, a raw buffer at t0, space3: 16 words "groups up to and with draw i" (all bits set behind the last), then a row for each draw:
  the words of b0 | a word for each view of space 2 (its place in the view heap) | two words for each address of space 1 (the place of a raw view of its buffer; bytes from there)
  | a word for each table of constants read at places worked out. The layout stands beside the code: (what, register, word of the row) each.
File: 'RUNS1\\0\\0\\0', count u32, 0 u32; count x (hash u64, at u64, code u32, entries u32, row bytes u32, 0 u32); then code, entries x 3 u32."""
import sys,re,os,struct,subprocess
sys.path.insert(0,'@WORK@/victory-cache/scripts')
DX='C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/dxc.exe'
VIEW,ADDRESS,CONSTANTS,TABLE=0,1,2,3   # of space 2; t of space 1; b of space 1 by address; b of space 1 as a view
DRAWS=16
class No(Exception): pass
def join(t):
    """The text of the joined form, its layout [(what, register, word)] and the bytes of a row."""
    L=t.split('\n')
    i0=next((i for i,l in enumerate(L) if l.startswith('target datalayout')),None)
    if i0 is None: raise No('no text')
    L=L[i0:]; T='\n'.join(L)
    md=dict(re.findall(r'^(!\d+) = (.*)$',T,re.M)); res=re.search(r'^!dx\.resources = !\{(!\d+)\}',T,re.M)
    if not res: raise No('reads nothing')
    res=res[1]; srv,uav,cbv,smp=[x.strip() for x in md[res][2:-1].split(',')]
    if uav!='null': raise No('writes')
    lists=lambda x:[] if x=='null' else [y.strip() for y in md[x][2:-1].split(',')]
    f=lambda m:[x.strip() for x in re.match(r'!\{i32 (\d+), (.*?) undef, !"[^"]*", i32 (\d+), i32 (\d+), i32 (-?\d+), i32 (\d+)',md[m]).groups()]
    S=[(m,*f(m)) for m in lists(srv)]; C=[(m,*f(m)) for m in lists(cbv)]
    keep_s=[];view=[];addr=[];cons=[];words=0;keep_c=[]
    for m,_,ty,sp,lo,n,kind in S:
        sp,lo,n=int(sp),int(lo),int(n)
        if n!=1: raise No('an array of views')
        if sp==1 and lo>=252: keep_s.append(m)
        elif sp==2: view.append(lo)
        elif sp==1 and lo<248 and kind=='11': addr.append(lo)
        else: raise No('t%d space %d kind %s'%(lo,sp,kind))
    for m,_,ty,sp,lo,n,size in C:
        sp,lo=int(sp),int(lo)
        if sp==0 and lo==0: words=int(size)//4
        elif sp==1: cons.append(lo)
        else: raise No('b%d space %d'%(lo,sp))
    body0=next(i for i,l in enumerate(L) if l.startswith('define void @main')); body1=next(i for i in range(body0,len(L)) if L[i]=='}')
    B=L[body0+1:body1]
    # which constants are read at places worked out
    han={};ann={}
    for l in B:
        m=re.match(r'  (%\d+) = call %dx.types.Handle @dx.op.createHandleFromBinding\(i32 217, %dx.types.ResBind (?:\{ i32 (\d+), i32 (\d+), i32 (\d+), i8 (\d+) \}|zeroinitializer), i32 (\S+), i1 (\w+)\)',l)
        if m: han[m[1]]=(int(m[5] or 0),int(m[4] or 0),int(m[2] or 0))
        elif 'createHandleFromBinding' in l: raise No('a handle: '+l[:120])
        m=re.match(r'  (%\d+) = call %dx.types.Handle @dx.op.annotateHandle\(i32 216, %dx.types.Handle (%\d+),',l)
        if m and m[2] in han: ann[m[1]]=han[m[2]]
        if '@dx.op.createHandle(' in l: raise No('old handles')
    anyw=set()
    for l in B:
        m=re.search(r'@dx.op.cbufferLoad\w*\.\w+\(i32 \d+, %dx.types.Handle (%\d+), i32 (\S+?)[,)]',l)
        if m and ann.get(m[1],(0,0,0))[:2]==(2,1):
            if m[2][0]=='%': anyw.add(ann[m[1]][2])
            if not re.search(r'@dx.op.cbufferLoadLegacy\.(i32|f32)\(',l): anyw.add(ann[m[1]][2])
        elif m and ann.get(m[1],(0,9,0))[:2]==(2,0) and not re.search(r'@dx.op.cbufferLoadLegacy\.(i32|f32)\(',l): raise No('words read as '+l[20:90])
    w=(words+3)//4*4; lay=[];at=w
    for r in sorted(view): lay.append((VIEW,r,at)); at+=1
    for r in sorted(addr): lay.append((ADDRESS,r,at)); at+=2
    for r in sorted(c for c in cons if c not in anyw): lay.append((CONSTANTS,r,at)); at+=2
    for r in sorted(anyw): lay.append((TABLE,r,at)); at+=1
    row=(at+3)//4*16
    nt=int(re.search(r'NumThreads=\((\d+),',t)[1]) if 'NumThreads=(' in t else None
    if nt is None: raise No('no size of a group')
    P=['  %jg = call i32 @dx.op.groupId.i32(i32 94, i32 0)','  %jb = call %dx.types.Handle @dx.op.createHandleFromBinding(i32 217, %dx.types.ResBind { i32 0, i32 0, i32 3, i8 0 }, i32 0, i1 false)',
       '  %jh = call %dx.types.Handle @dx.op.annotateHandle(i32 216, %dx.types.Handle %jb, %dx.types.ResourceProperties { i32 11, i32 0 })']
    load=lambda n,o:'  %%%s = call %%dx.types.ResRet.i32 @dx.op.rawBufferLoad.i32(i32 139, %%dx.types.Handle %%jh, i32 %s, i32 undef, i8 15, i32 4)'%(n,o)
    k='0';mx='0'
    for i in range(DRAWS):
        if i%4==0: P.append(load('je%d'%(i//4),4*i))
        P+=['  %%jx%d = extractvalue %%dx.types.ResRet.i32 %%je%d, %d'%(i,i//4,i%4),'  %%jc%d = icmp uge i32 %%jg, %%jx%d'%(i,i),'  %%jz%d = zext i1 %%jc%d to i32'%(i,i),'  %%jk%d = add i32 %s, %%jz%d'%(i,k,i),
            '  %%jm%d = select i1 %%jc%d, i32 %%jx%d, i32 %s'%(i,i,i,mx)]; k='%%jk%d'%i; mx='%%jm%d'%i
    P+=['  %%jl = sub i32 %%jg, %s'%mx,'  %%jr = mul i32 %s, %d'%(k,row),'  %%jo = add i32 %%jr, %d'%(4*DRAWS)]
    for v in range(row//16): P+=['  %%jp%d = add i32 %%jo, %d'%(v,16*v),load('jw%d'%v,'%%jp%d'%v)]
    val={}
    def word(x):
        if x not in val: val[x]='%%jv%d'%x; P.append('  %%jv%d = extractvalue %%dx.types.ResRet.i32 %%jw%d, %d'%(x,x//4,x%4))
        return val[x]
    where={(what,r):x for what,r,x in lay}
    for what,r,x in lay:
        word(x)
        if what in(ADDRESS,CONSTANTS): word(x+1)
    N=[];was={};n=0;used=set();conv={}
    for l in B:
        m=re.match(r'  (%\d+) = call %dx.types.Handle @dx.op.createHandleFromBinding\(',l)
        if m:
            c,sp,r=han[m[1]]
            if c==0 and sp==1 and r>=252 or c==3: N.append(l); continue   # (the shared views; a sampler of the signature's own)
            what=VIEW if c==0 and sp==2 else ADDRESS if c==0 else None if sp==0 else TABLE if r in anyw else CONSTANTS
            if what is None: N.append('  %s = call %%dx.types.Handle @dx.op.createHandleFromBinding(i32 217, %%dx.types.ResBind { i32 0, i32 0, i32 3, i8 0 }, i32 0, i1 false)'%m[1]); was[m[1]]=('W',0); continue
            N.append('  %s = call %%dx.types.Handle @dx.op.createHandleFromHeap(i32 218, i32 %s, i1 false, i1 false)'%(m[1],val[where[what,r]])); was[m[1]]=(what,where[what,r]); continue
        m=re.match(r'  (%\d+) = call %dx.types.Handle @dx.op.annotateHandle\(i32 216, %dx.types.Handle (%\d+), (.*)$',l)
        if m and m[2] in was:
            k0=was[m[2]]; was[m[1]]=k0
            N.append(l if k0[0] in(VIEW,ADDRESS,TABLE) else '  %s = call %%dx.types.Handle @dx.op.annotateHandle(i32 216, %%dx.types.Handle %s, %%dx.types.ResourceProperties { i32 11, i32 0 })'%(m[1],m[2])); continue
        m=re.match(r'  (%\d+) = call %dx.types.CBufRet.(i32|f32) @dx.op.cbufferLoadLegacy.(?:i32|f32)\(i32 59, %dx.types.Handle (%\d+), i32 (\S+)\)',l)
        if m and m[3] in was and was[m[3]][0] in('W',CONSTANTS):
            ty=m[2]
            if was[m[3]][0]=='W':
                if m[4][0]=='%': N+=['  %%jy%d = shl i32 %s, 4'%(n,m[4]),'  %%jq%d = add i32 %%jo, %%jy%d'%(n,n)]; o='%%jq%d'%n; n+=1
                else: N.append('  %%jq%d = add i32 %%jo, %d'%(n,16*int(m[4]))); o='%%jq%d'%n; n+=1
            else: N.append('  %%jq%d = add i32 %s, %d'%(n,val[was[m[3]][1]+1],16*int(m[4]))); o='%%jq%d'%n; n+=1
            conv[m[1]]=ty; used.add(ty)
            N.append('  %s = call %%dx.types.ResRet.%s @dx.op.rawBufferLoad.%s(i32 139, %%dx.types.Handle %s, i32 %s, i32 undef, i8 15, i32 4)'%(m[1],ty,ty,m[3],o)); continue
        m=re.match(r'  (%\d+) = extractvalue %dx.types.CBufRet.(?:i32|f32) (%\d+), (\d)',l)
        if m and m[2] in conv: N.append('  %s = extractvalue %%dx.types.ResRet.%s %s, %s'%(m[1],conv[m[2]],m[2],m[3])); continue
        m=re.search(r'@dx.op.(\w+)\.\w+\(i32 (\d+), %dx.types.Handle (%\d+)',l)
        if m and m[3] in was and was[m[3]][0]==ADDRESS:
            q=re.match(r'(  %\d+ = call \S+ @dx.op.rawBufferLoad\.\w+\(i32 139, %dx.types.Handle %\d+, i32 )(\S+)(, i32 undef.*)$',l)
            if not q: raise No('an address used by '+m[1])
            N+=['  %%jq%d = add i32 %s, %s'%(n,q[2],val[was[m[3]][1]+1]),q[1]+'%%jq%d'%n+q[3]]; n+=1; continue
        m=re.match(r'  (%\d+) = call i32 @dx.op.groupId.i32\(i32 94, i32 (\d)\)',l)
        if m and m[2]=='0': N.append('  %s = add i32 %%jl, 0'%m[1]); continue
        m=re.match(r'  (%\d+) = call i32 @dx.op.threadId.i32\(i32 93, i32 (\d)\)',l)
        if m and m[2]=='0':
            N+=['  %%jt%d = call i32 @dx.op.threadId.i32(i32 93, i32 0)'%n,'  %%ju%d = mul i32 %s, %d'%(n,mx,nt),'  %s = sub i32 %%jt%d, %%ju%d'%(m[1],n,n)]; n+=1; continue
        N.append(l)
    head,tail=L[:body0],L[body1:]; T2='\n'.join(L)
    types=[('%dx.types.Handle','{ i8* }'),('%dx.types.ResBind','{ i32, i32, i32, i8 }'),('%dx.types.ResourceProperties','{ i32, i32 }'),('%dx.types.ResRet.i32','{ i32, i32, i32, i32, i32 }'),('%dx.types.ResRet.f32','{ float, float, float, float, i32 }'),('%struct.ByteAddressBuffer','{ i32 }')]
    head=[l for l in head]+[a+' = type '+b for a,b in types if a+' = type' not in T2]
    dec=[('dx.op.groupId.i32','declare i32 @dx.op.groupId.i32(i32, i32) #90'),('dx.op.createHandleFromBinding','declare %dx.types.Handle @dx.op.createHandleFromBinding(i32, %dx.types.ResBind, i32, i1) #90'),
         ('dx.op.annotateHandle','declare %dx.types.Handle @dx.op.annotateHandle(i32, %dx.types.Handle, %dx.types.ResourceProperties) #90'),('dx.op.createHandleFromHeap','declare %dx.types.Handle @dx.op.createHandleFromHeap(i32, i32, i1, i1) #90'),
         ('dx.op.rawBufferLoad.i32','declare %dx.types.ResRet.i32 @dx.op.rawBufferLoad.i32(i32, %dx.types.Handle, i32, i32, i8, i32) #91'),('dx.op.rawBufferLoad.f32','declare %dx.types.ResRet.f32 @dx.op.rawBufferLoad.f32(i32, %dx.types.Handle, i32, i32, i8, i32) #91')]
    text='\n'.join(P+N); add=[d for a,d in dec if '@'+a+'(' in text and not re.search(r'^declare .*@'+re.escape(a)+r'\(',T2,re.M)]
    out='\n'.join(head+[L[body0]]+P+N+['}']+['']+add+tail[1:])
    out+='\nattributes #90 = { nounwind readnone }\nattributes #91 = { nounwind readonly }\n' if add else ''
    # what it reads now: the shared views, what stays, the run
    new=keep_s; ids=[]
    for i,m in enumerate(new): out=re.sub(r'^%s = !\{i32 \d+,'%re.escape(m),lambda _:'%s = !{i32 %d,'%(m,i),out,flags=re.M)
    out=re.sub(r'^%s = .*$'%re.escape(res),lambda _:'%s = !{!9001, null, null, %s}'%(res,smp),out,flags=re.M)
    out+='\n!9001 = !{%s}\n!9002 = !{i32 %d, %%struct.ByteAddressBuffer* undef, !"", i32 3, i32 0, i32 1, i32 11, i32 0, null}\n'%(', '.join(new+['!9002']),len(new))
    # drop declarations nobody calls (the validator wants none)
    calls=set(re.findall(r'@(dx\.op\.[\w.]+)\(',text)); O=[]
    for l in out.split('\n'):
        m=re.match(r'declare .*@(dx\.op\.[\w.]+)\(',l)
        if m and m[1] not in calls: continue
        O.append(l)
    out='\n'.join(O)
    # the flag for views taken by their place in the heap
    m=re.search(r'^!dx\.entryPoints = !\{(!\d+)\}',out,re.M); e=re.search(r'^%s = !\{.*, (!\d+|null)\}$'%re.escape(m[1]),out,re.M)[1]
    if e=='null': raise No('no properties')
    if '@dx.op.createHandleFromHeap(' in text:
        def flag(q): return q[1]+str(int(q[2])|(1<<25))
        a=re.search(r'^%s = .*$'%re.escape(e),out,re.M)[0]
        b=re.sub(r'(!\{i32 0, i64 )(\d+)',flag,a) if re.search(r'i32 0, i64 \d+',a) else a.replace('!{','!{i32 0, i64 %d, '%(1<<25),1); out=out.replace(a,b)
    return out,lay,row
def one(a):
    h,code,O=a; import ctypes; ctypes.windll.kernel32.SetPriorityClass(ctypes.windll.kernel32.GetCurrentProcess(),0x40)
    p='%s/%s'%(O,h); open(p+'.was','wb').write(code); t=subprocess.run([DX,'-dumpbin',(p+'.was').replace('/','\\')],capture_output=True,text=True,errors='replace').stdout; os.remove(p+'.was')
    try: o,lay,row=join(t)
    except No as e: return h,None,'%s'%e
    except Exception as e: return h,None,'fault: %r'%e
    import dxasm
    try: c=dxasm.sign(dxasm.assemble(o))
    except SystemExit as e: open(p+'.bad.ll','w',encoding='utf8').write(o); return h,None,'refused: '+str(e)[:230].replace('\n',' | ')
    except Exception as e: open(p+'.bad.ll','w',encoding='utf8').write(o); return h,None,'assembler: %r'%e
    return h,(c,lay,row),''
if __name__=='__main__':
    import regs,collections as Co; from multiprocessing import Pool
    f,r=regs.rows(sys.argv[1]); O='@WORK@/victory-cache/rga/join'; os.makedirs(O,exist_ok=True); want={int(x,16) for x in sys.argv[3:]}
    J=[('%016x'%k[0],regs.code(f,r[k]),O) for k in r if k[1]==4 and k[2] in(0,2) and(not want or k[0] in want)]; print(len(J),'mesh programs')
    with Pool(int(os.environ.get('N','34'))) as p: Z=p.map(one,J,chunksize=2)
    ok=sorted((int(h,16),z) for h,z,_ in Z if z); why=Co.Counter(re.sub(r'%?\d+','#',w)[:150] for _,z,w in Z if not z)
    print(len(ok),'joined'); [print(n,w) for w,n in why.most_common(12)]; [print('e.g.',h,w[:400]) for h,z,w in Z if not z][:0]
    for w0,_ in why.most_common(4): print('  e.g.',next((h,w[:330]) for h,z,w in Z if not z and re.sub(r'%?\d+','#',w)[:150]==w0))
    at=16+32*len(ok); H=[];D=b''
    for h,(c,lay,row) in ok: H.append(struct.pack('<QQIIII',h,at+len(D),len(c),len(lay),row,0)); D+=c+b''.join(struct.pack('<III',*e) for e in lay)
    open(sys.argv[2],'wb').write(b'RUNS1\0\0\0'+struct.pack('<II',len(ok),0)+b''.join(H)+D); print(sys.argv[2],16+32*len(ok)+len(D),'bytes; rows of',sorted(Co.Counter(z[2] for _,z in ok).items()))
