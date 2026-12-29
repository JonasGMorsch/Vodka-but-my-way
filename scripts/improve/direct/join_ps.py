"""The joined form of pixel programs, and what the mesh programs in front of them need for it.
usage: join_ps.py <pack> <out.runs> [N=<so many at once>, idle priority]   writes <out.runs> (every mesh program that join_ms.py can do; the last word of its line in the
table says whether it hands the number on) and <out.pixels> (the same kind of file, for pixel programs).
Pixel: one more flat input, the draw's number in its run. Its own values stand in a row (raw buffer t1, space3; number x bytes of a row), as in join_ms.py. A wave may
hold pixels of several draws, so all of it stands in a loop that takes one draw at a time: that way every place and address is the same for all lanes at work. A quad
is always of one draw, so derivatives stay right. The way out of the loop hangs on a constant of memory (`dx.break`, as DXC does it): else the compiler moves the work behind the loop.
No wave can hold more draws than a run has (16), so after 17 turns it ends whatever happens: nothing here can keep the card for ever.
Mesh: the joined form with one more flat output for each vertex."""
import sys,re,os
HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE)
import join_ms as J
from join_ms import No,VIEW,ADDRESS,CONSTANTS,TABLE
NEXT=bool(os.environ.get('JOIN_NEXT'))   # (for the analyzer alone: the next free register in place of a fixed one)
ROW,NAME=30,'JOINED'     # the register both sides name for the number
def element(i,row): return '!{i32 %d, !"%s", i8 5, i8 0, !9100, i8 1, i32 1, i8 1, i32 %d, i8 0, !9103}'%(i,NAME,row)
def signature(out,which):
    """One more element at the end of the input (0) or output (1) signature; its number."""
    ep=re.search(r'^!dx\.entryPoints = !\{(!\d+)\}',out,re.M)[1]; sg=re.search(r'^%s = !\{void \(\)\* @main, !"main", (!\d+|null)'%ep,out,re.M)[1]
    if sg=='null': raise No('no signature')
    parts=re.search(r'^%s = !\{(.*)\}$'%re.escape(sg),out,re.M)[1].split(', '); lst=parts[which]
    top=0
    if lst=='null': els=[]; parts[which]='!9101'; out=re.sub(r'^%s = .*$'%re.escape(sg),lambda _:'%s = !{%s}'%(sg,', '.join(parts)),out,flags=re.M); out+='\n!9101 = !{!9102}\n'
    else:
        els=re.search(r'^%s = !\{(.*)\}$'%re.escape(lst),out,re.M)[1].split(', ')
        for e in els:
            m=re.search(r'^%s = !\{i32 \d+, !"[^"]*", i8 \d+, i8 (\d+), !\d+, i8 \d+, i32 (\d+), i8 \d+, i32 (-?\d+),'%re.escape(e),out,re.M)
            top=max(top,int(m[3])+int(m[2]))
            if int(m[3])+int(m[2])>ROW: raise No('register %d is taken'%ROW)
        out=re.sub(r'^%s = .*$'%re.escape(lst),lambda _:'%s = !{%s}'%(lst,', '.join(els+['!9102'])),out,flags=re.M)
    out+='\n!9100 = !{i32 0}\n!9103 = !{i32 3, i32 1}\n!9102 = %s\n'%element(len(els),top if NEXT else ROW)
    return out,len(els)
def strip_state(out):
    """The table of what depends on what (dx.viewIdState) is of the old signature: the assembler makes it anew."""
    return re.sub(r'^!dx\.viewIdState = .*\n','',out,flags=re.M)
def mesh(joined):
    """`joined`: text out of join_ms.join."""
    out,i=signature(strip_state(joined),1); k='%%jk%d'%(J.DRAWS-1); n=0; O=[]
    for l in out.split('\n'):
        O.append(l); m=re.match(r'  call void @dx\.op\.storeVertexOutput\.f32\(i32 171, i32 0, i32 0, i8 0, float \S+, i32 (\S+?)\)',l)
        if m: O.append('  call void @dx.op.storeVertexOutput.i32(i32 171, i32 %d, i32 0, i8 0, i32 %s, i32 %s)'%(i,k,m[1])); n+=1
    if not n: raise No('no place of a vertex')
    out='\n'.join(O)
    if not re.search(r'^declare void @dx\.op\.storeVertexOutput\.i32\(',out,re.M): out=re.sub(r'^(declare void @dx\.op\.storeVertexOutput)\.f32\(i32, i32, i32, i8, float, i32\)',r'\1.i32(i32, i32, i32, i8, i32, i32)\n\1.f32(i32, i32, i32, i8, float, i32)',out,count=1,flags=re.M)
    return out
def pixel(t):
    L=t.split('\n'); i0=next(i for i,l in enumerate(L) if l.startswith('target datalayout')); L=L[i0:]; T='\n'.join(L)
    md=dict(re.findall(r'^(!\d+) = (.*)$',T,re.M)); r=re.search(r'^!dx\.resources = !\{(!\d+)\}',T,re.M)
    if not r: raise No('reads nothing')
    res=r[1]; srv,uav,cbv,smp=[x.strip() for x in md[res][2:-1].split(',')]
    lists=lambda x:[] if x=='null' else [y.strip() for y in md[x][2:-1].split(',')]
    f=lambda m:[x.strip() for x in re.match(r'!\{i32 (\d+), (.*?) undef, !"[^"]*", i32 (\d+), i32 (\d+), i32 (-?\d+), i32 (\d+)',md[m]).groups()]
    keep=[];view=[];addr=[];cons=[];words=0
    for m in lists(srv):
        _,ty,sp,lo,n,kind=f(m); sp,lo,n=int(sp),int(lo),int(n)
        if n!=1: raise No('an array of views')
        if sp==1 and lo>=252: keep.append(m)
        elif sp==2: view.append(lo)
        elif sp==1 and lo<248 and kind=='11': addr.append(lo)
        else: raise No('t%d space %d kind %s'%(lo,sp,kind))
    if uav!='null': raise No('writes buffers')
    for m in lists(cbv):
        _,ty,sp,lo,n,size=f(m); sp,lo=int(sp),int(lo)
        if sp==0 and lo==0: words=int(size)//4
        elif sp==1: cons.append(lo)
        else: raise No('b%d space %d'%(lo,sp))
    b0=next(i for i,l in enumerate(L) if l.startswith('define void @main')); b1=next(i for i in range(b0,len(L)) if L[i]=='}'); B=L[b0+1:b1]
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
            if m[2][0]=='%' or not re.search(r'@dx.op.cbufferLoadLegacy\.(i32|f32)\(',l): anyw.add(ann[m[1]][2])
        elif m and ann.get(m[1],(0,9,0))[:2]==(2,0) and not re.search(r'@dx.op.cbufferLoadLegacy\.(i32|f32)\(',l): raise No('words read as '+l[20:90])
    lay=[];at=(words+3)//4*4
    for r in sorted(view): lay.append((VIEW,r,at)); at+=1
    for r in sorted(addr): lay.append((ADDRESS,r,at)); at+=2
    for r in sorted(c for c in cons if c not in anyw): lay.append((CONSTANTS,r,at)); at+=2
    for r in sorted(anyw): lay.append((TABLE,r,at)); at+=1
    row=(at+3)//4*16
    if not row: raise No('has nothing of its own')
    load=lambda n,o:'  %%%s = call %%dx.types.ResRet.i32 @dx.op.rawBufferLoad.i32(i32 139, %%dx.types.Handle %%jh, i32 %s, i32 undef, i8 15, i32 4)'%(n,o)
    P=['  %jnum = call i32 @dx.op.loadInput.i32(i32 4, i32 JSIG, i32 0, i8 0, i32 undef)','  br label %jhead','','jhead:                                            ; preds = %jlatch, %0','  %jturn = phi i32 [ 0, %0 ], [ %jnext, %jlatch ]',
       '  %jfirst = call i32 @dx.op.waveReadLaneFirst.i32(i32 118, i32 %jnum)','  %jmine = icmp eq i32 %jnum, %jfirst','  br i1 %jmine, label %jbody, label %jlatch','','jbody:                                            ; preds = %jhead',
       '  %jb = call %dx.types.Handle @dx.op.createHandleFromBinding(i32 217, %dx.types.ResBind { i32 1, i32 1, i32 3, i8 0 }, i32 1, i1 false)',
       '  %jh = call %dx.types.Handle @dx.op.annotateHandle(i32 216, %dx.types.Handle %jb, %dx.types.ResourceProperties { i32 11, i32 0 })','  %%jo = mul i32 %%jfirst, %d'%row]
    for v in range(row//16): P+=['  %%jp%d = add i32 %%jo, %d'%(v,16*v),load('jw%d'%v,'%%jp%d'%v)]
    val={}
    def word(x):
        if x not in val: val[x]='%%jv%d'%x; P.append('  %%jv%d = extractvalue %%dx.types.ResRet.i32 %%jw%d, %d'%(x,x//4,x%4))
    where={(what,r):x for what,r,x in lay}
    for what,r,x in lay:
        word(x)
        if what in(ADDRESS,CONSTANTS): word(x+1)
    N=[];was={};n=0;conv={}
    for l in B:
        l=re.sub(r'(\[ [^\[\]]+, )%0( \])',r'\1%jbody\2',l) if ' = phi ' in l else l
        if l.strip()=='ret void': N.append('  br label %jend'); continue
        m=re.match(r'  (%\d+) = call %dx.types.Handle @dx.op.createHandleFromBinding\(',l)
        if m:
            c,sp,r=han[m[1]]
            if c==0 and sp==1 and r>=252 or c==3: N.append(l); continue
            what=VIEW if c==0 and sp==2 else ADDRESS if c==0 else None if sp==0 else TABLE if r in anyw else CONSTANTS
            if what is None: N.append('  %s = call %%dx.types.Handle @dx.op.createHandleFromBinding(i32 217, %%dx.types.ResBind { i32 1, i32 1, i32 3, i8 0 }, i32 1, i1 false)'%m[1]); was[m[1]]=('W',0); continue
            N.append('  %s = call %%dx.types.Handle @dx.op.createHandleFromHeap(i32 218, i32 %s, i1 false, i1 false)'%(m[1],val[where[what,r]])); was[m[1]]=(what,where[what,r]); continue
        m=re.match(r'  (%\d+) = call %dx.types.Handle @dx.op.annotateHandle\(i32 216, %dx.types.Handle (%\d+), (.*)$',l)
        if m and m[2] in was:
            k0=was[m[2]]; was[m[1]]=k0
            N.append(l if k0[0] in(VIEW,ADDRESS,TABLE) else '  %s = call %%dx.types.Handle @dx.op.annotateHandle(i32 216, %%dx.types.Handle %s, %%dx.types.ResourceProperties { i32 11, i32 0 })'%(m[1],m[2])); continue
        m=re.match(r'  (%\d+) = call %dx.types.CBufRet.(i32|f32) @dx.op.cbufferLoadLegacy.(?:i32|f32)\(i32 59, %dx.types.Handle (%\d+), i32 (\S+)\)',l)
        if m and m[3] in was and was[m[3]][0] in('W',CONSTANTS):
            ty=m[2]; base='%jo' if was[m[3]][0]=='W' else val[was[m[3]][1]+1]
            if m[4][0]=='%': N+=['  %%jy%d = shl i32 %s, 4'%(n,m[4]),'  %%jq%d = add i32 %s, %%jy%d'%(n,base,n)]
            else: N.append('  %%jq%d = add i32 %s, %d'%(n,base,16*int(m[4])))
            conv[m[1]]=ty; N.append('  %s = call %%dx.types.ResRet.%s @dx.op.rawBufferLoad.%s(i32 139, %%dx.types.Handle %s, i32 %%jq%d, i32 undef, i8 15, i32 4)'%(m[1],ty,ty,m[3],n)); n+=1; continue
        m=re.match(r'  (%\d+) = extractvalue %dx.types.CBufRet.(?:i32|f32) (%\d+), (\d)',l)
        if m and m[2] in conv: N.append('  %s = extractvalue %%dx.types.ResRet.%s %s, %s'%(m[1],conv[m[2]],m[2],m[3])); continue
        m=re.search(r'@dx.op.(\w+)\.\w+\(i32 (\d+), %dx.types.Handle (%\d+)',l)
        if m and m[3] in was and was[m[3]][0]==ADDRESS:
            q=re.match(r'(  %\d+ = call \S+ @dx.op.rawBufferLoad\.\w+\(i32 139, %dx.types.Handle %\d+, i32 )(\S+)(, i32 undef.*)$',l)
            if not q: raise No('an address used by '+m[1])
            N+=['  %%jq%d = add i32 %s, %s'%(n,q[2],val[was[m[3]][1]+1]),q[1]+'%%jq%d'%n+q[3]]; n+=1; continue
        N.append(l)
    E=['','jend:','  %jcond = load i32, i32* getelementptr inbounds ([1 x i32], [1 x i32]* @dx.break.cond, i32 0, i32 0), align 4','  %jbreak = icmp eq i32 %jcond, 0','  br i1 %jbreak, label %jout, label %jlatch','','jlatch:','  %jnext = add i32 %jturn, 1','  %jmore = icmp ult i32 %jnext, 17','  br i1 %jmore, label %jhead, label %jout','','jout:','  ret void']
    text='\n'.join(P+N+E); T2='\n'.join(L)
    types=[('%dx.types.Handle','{ i8* }'),('%dx.types.ResBind','{ i32, i32, i32, i8 }'),('%dx.types.ResourceProperties','{ i32, i32 }'),('%dx.types.ResRet.i32','{ i32, i32, i32, i32, i32 }'),('%dx.types.ResRet.f32','{ float, float, float, float, i32 }'),('%struct.ByteAddressBuffer','{ i32 }')]
    dec=[('dx.op.loadInput.i32','declare i32 @dx.op.loadInput.i32(i32, i32, i32, i8, i32) #90'),('dx.op.waveReadLaneFirst.i32','declare i32 @dx.op.waveReadLaneFirst.i32(i32, i32) #92'),
         ('dx.op.createHandleFromBinding','declare %dx.types.Handle @dx.op.createHandleFromBinding(i32, %dx.types.ResBind, i32, i1) #90'),('dx.op.annotateHandle','declare %dx.types.Handle @dx.op.annotateHandle(i32, %dx.types.Handle, %dx.types.ResourceProperties) #90'),
         ('dx.op.createHandleFromHeap','declare %dx.types.Handle @dx.op.createHandleFromHeap(i32, i32, i1, i1) #90'),('dx.op.rawBufferLoad.i32','declare %dx.types.ResRet.i32 @dx.op.rawBufferLoad.i32(i32, %dx.types.Handle, i32, i32, i8, i32) #91'),
         ('dx.op.rawBufferLoad.f32','declare %dx.types.ResRet.f32 @dx.op.rawBufferLoad.f32(i32, %dx.types.Handle, i32, i32, i8, i32) #91')]
    head=L[:b0]+[a+' = type '+b for a,b in types if a+' = type' not in T2]+['@dx.break.cond = internal constant [1 x i32] zeroinitializer','']
    add=[d for a,d in dec if '@'+a+'(' in text and not re.search(r'^declare .*@'+re.escape(a)+r'\(',T2,re.M)]
    out='\n'.join(head+[L[b0],text,'}','']+add+L[b1+1:])+'\nattributes #90 = { nounwind readnone }\nattributes #91 = { nounwind readonly }\nattributes #92 = { nounwind }\n'
    for i,m in enumerate(keep): out=re.sub(r'^%s = !\{i32 \d+,'%re.escape(m),lambda _:'%s = !{i32 %d,'%(m,i),out,flags=re.M)
    out=re.sub(r'^%s = .*$'%re.escape(res),lambda _:'%s = !{!9001, null, null, %s}'%(res,smp),out,flags=re.M)
    out+='\n!9001 = !{%s}\n!9002 = !{i32 %d, %%struct.ByteAddressBuffer* undef, !"", i32 3, i32 1, i32 1, i32 11, i32 0, null}\n'%(', '.join(keep+['!9002']),len(keep))
    calls=set(re.findall(r'@(dx\.op\.[\w.]+)\(',text))
    out='\n'.join(l for l in out.split('\n') if not((m:=re.match(r'declare .*@(dx\.op\.[\w.]+)\(',l)) and m[1] not in calls))
    out,i=signature(strip_state(out),0); out=out.replace('i32 JSIG','i32 %d'%i)
    # flags: views by their place in the heap, wave operations
    want=(1<<19)|((1<<25) if '@dx.op.createHandleFromHeap(' in text else 0)
    ep=re.search(r'^!dx\.entryPoints = !\{(!\d+)\}',out,re.M)[1]; e=re.search(r'^%s = !\{.*, (!\d+|null)\}$'%ep,out,re.M)[1]
    if e=='null': out=re.sub(r'^(%s = !\{.*, )null\}$'%ep,r'\1!9200}',out,flags=re.M)+'\n!9200 = !{i32 0, i64 %d}\n'%want
    else:
        a=re.search(r'^%s = .*$'%re.escape(e),out,re.M)[0]
        b=re.sub(r'(!\{i32 0, i64 )(\d+)',lambda q:q[1]+str(int(q[2])|want),a) if re.search(r'i32 0, i64 \d+',a) else a.replace('!{','!{i32 0, i64 %d, '%want,1); out=out.replace(a,b)
    return out,lay,row
def signed(o):
    import dxasm
    try: return dxasm.sign(dxasm.assemble(o))
    except SystemExit as e:
        # (The validator says which flags the program needs. What it is told to do beside that, as testing the depth early, is not in its numbers: only what differs is turned.)
        q=re.search(r'Flags declared=(\d+), actual=(\d+)',str(e))
        if not q: raise
        ep=re.search(r'^!dx\.entryPoints = !\{(!\d+)\}',o,re.M)[1]; m=re.search(r'^%s = !\{.*, (!\d+)\}$'%ep,o,re.M)[1]
        o,n=re.subn(r'^(%s = !\{.*?i32 0, i64 )(\d+)'%m,lambda x:x[1]+str(int(x[2])^int(q[1])^int(q[2])),o,flags=re.M)
        if n!=1: raise
        return dxasm.sign(dxasm.assemble(o))
def one(a):
    stage,h,code,O=a; import ctypes,dxasm; ctypes.windll.kernel32.SetPriorityClass(ctypes.windll.kernel32.GetCurrentProcess(),0x40)
    p='%s/%d-%s'%(O,stage,h); open(p,'wb').write(code); t=dxasm.text(p); os.remove(p); why=''
    try:
        if stage==2: o,lay,row=pixel(t); return stage,h,(signed(o),lay,row,0),''
        o,lay,row=J.join(t)
        try: return stage,h,(signed(mesh(o)),lay,row,1),''
        except (No,SystemExit) as e: why='does not hand it on: '+str(e)[:200].replace('\n',' | ')
        return stage,h,(signed(o),lay,row,0),why
    except No as e: return stage,h,None,str(e)
    except SystemExit as e: return stage,h,None,'refused: '+str(e)[:230].replace('\n',' | ')
    except Exception as e: return stage,h,None,'fault: %r'%e
def write(path,ok):
    import struct
    at=16+32*len(ok); H=[];D=[];n=0
    for h,(c,lay,row,hands) in ok:
        H.append(struct.pack('<QQIIII',h,at+n,len(c),len(lay),row,hands)); d=c+b''.join(struct.pack('<III',*e) for e in lay); D.append(d); n+=len(d)
    open(path,'wb').write(b'RUNS1\0\0\0'+struct.pack('<II',len(ok),0)+b''.join(H)+b''.join(D)); print(path,at+n,'bytes,',len(ok),'programs')
if __name__=='__main__':
    import regs,tempfile,collections as Co; from multiprocessing import Pool
    f,r=regs.rows(sys.argv[1]); O=tempfile.mkdtemp(prefix='join-').replace('\\','/')
    jobs=[(k[1],'%016x'%k[0],regs.code(f,r[k]),O) for k in r if k[1]==4 and k[2] in(0,2) or k[1]==2 and k[2]==0]; print(len(jobs),'programs')
    with Pool(int(os.environ.get('N') or max(1,(os.cpu_count() or 2)-2))) as p: Z=p.map(one,jobs,chunksize=2)
    for s,name,path in ((4,'mesh',sys.argv[2]),(2,'pixel',os.path.splitext(sys.argv[2])[0]+'.pixels')):
        ok=sorted((int(h,16),z) for x,h,z,_ in Z if x==s and z); why=Co.Counter(re.sub(r'%?\d+','#',w)[:120] for x,_,_,w in Z if x==s and w)
        print(name,len(ok),'of',sum(x==s for x,*_ in Z),'; hand it on',sum(z[3] for _,z in ok)); [print('  ',n,w) for w,n in why.most_common(8)]; write(path,ok)
    os.rmdir(O) if not os.listdir(O) else None
