"""An older version that lost: use scripts/improve/direct/make-pack.ps1. Kept because other tools here load it."""
"""12/27: the pixel half of joined draws. A pixel program's form that finds what is its draw's own (constants and raw buffers of the title's tables 1 and up, and root views) by a row
of a run: the mesh program hands on where the row lies (RUN, a whole number, the same for a triangle). What a frame has once stays bound.
Row: 64 bytes, for each a pair of words: the place of a raw view, the same for all draws of a run, and the bytes from there. usage: as a module (join, mesh)"""
import re
class No(Exception): pass
def meta(T):
    md=dict(re.findall(r'^(!\d+) = (.*)$',T,re.M)); e=re.search(r'^!dx\.entryPoints = !\{(!\d+)\}',T,re.M)[1]
    m=re.match(r'!\{.*?, !"main", (!\d+|null), (!\d+|null), (!\d+|null)\}',md[e]); return md,e,m[1],m[2],m[3]
def lst(md,x): return [] if x=='null' else [y.strip() for y in md[x][2:-1].split(',')]
def element(md,l,name,mask):
    """the metadata lines of one element more, and its number"""
    rows=0; ids=lst(md,l)
    for m in ids:
        q=re.match(r'!\{i32 \d+, !"([^"]*)", i8 \d+, i8 \d+, !\d+, i8 \d+, i32 (\d+), i8 \d+, i32 (-?\d+), i8 (-?\d+)',md[m])
        if not q: raise No('an element: '+md[m][:80])
        rows=max(rows,int(q[3])+int(q[2]))
    if rows>=31: raise No('no room for a value more')
    n=len(ids); return n,['!9101 = !{i32 %d, !"%s", i8 5, i8 0, !9102, i8 1, i32 1, i8 1, i32 %d, i8 0, %s}'%(n,name,rows,'!9103' if mask else 'null'),'!9102 = !{i32 0}']+(['!9103 = !{i32 3, i32 1}'] if mask else []),'!{'+', '.join(ids+['!9101'])+'}'
TYPES=[('%dx.types.Handle','{ i8* }'),('%dx.types.ResBind','{ i32, i32, i32, i8 }'),('%dx.types.ResourceProperties','{ i32, i32 }'),('%dx.types.ResRet.i32','{ i32, i32, i32, i32, i32 }'),('%dx.types.ResRet.f32','{ float, float, float, float, i32 }'),('%struct.ByteAddressBuffer','{ i32 }')]
DEC=[('dx.op.createHandleFromBinding','declare %dx.types.Handle @dx.op.createHandleFromBinding(i32, %dx.types.ResBind, i32, i1) #90'),('dx.op.annotateHandle','declare %dx.types.Handle @dx.op.annotateHandle(i32, %dx.types.Handle, %dx.types.ResourceProperties) #90'),
 ('dx.op.createHandleFromHeap','declare %dx.types.Handle @dx.op.createHandleFromHeap(i32, i32, i1, i1) #90'),('dx.op.rawBufferLoad.i32','declare %dx.types.ResRet.i32 @dx.op.rawBufferLoad.i32(i32, %dx.types.Handle, i32, i32, i8, i32) #91'),
 ('dx.op.rawBufferLoad.f32','declare %dx.types.ResRet.f32 @dx.op.rawBufferLoad.f32(i32, %dx.types.Handle, i32, i32, i8, i32) #91'),('dx.op.loadInput.i32','declare i32 @dx.op.loadInput.i32(i32, i32, i32, i8, i32) #90'),('dx.op.storeVertexOutput.i32','declare void @dx.op.storeVertexOutput.i32(i32, i32, i32, i8, i32, i32) #92')]
def close(L,body0,body1,B,md_new,md_change):
    T2='\n'.join(L); head=L[:body0]+[a+' = type '+b for a,b in TYPES if a+' = type' not in T2]; text='\n'.join(B)
    add=[d for a,d in DEC if '@'+a+'(' in text and not re.search(r'^declare .*@'+re.escape(a)+r'\(',T2,re.M)]
    out='\n'.join(head+[L[body0]]+B+['}','']+add+L[body1+1:])+'\n'+''.join('attributes #%d = { nounwind %s}\n'%(n,w) for n,w in ((90,'readnone '),(91,'readonly '),(92,'')) if '#%d'%n in '\n'.join(add))
    for k,v in md_change.items(): out,c=re.subn(r'^%s = .*$'%re.escape(k),lambda _:k+' = '+v,out,flags=re.M); assert c==1,k
    out+='\n'.join(md_new)+'\n'; calls=set(re.findall(r'@(dx\.op\.[\w.]+)\(',text))
    return '\n'.join(l for l in out.split('\n') if not((m:=re.match(r'declare .*@(dx\.op\.[\w.]+)\(',l)) and m[1] not in calls))
def body(t):
    L=t.split('\n'); L=L[next(i for i,l in enumerate(L) if l.startswith('target datalayout')):]; b0=next(i for i,l in enumerate(L) if l.startswith('define void @main')); b1=next(i for i in range(b0,len(L)) if L[i]=='}'); return L,b0,b1
def heap_flag(md,e,change):
    if e=='null': raise No('no properties')
    a=change.get(e,md[e]); change[e]=re.sub(r'(!\{i32 0, i64 )(\d+)',lambda q:q[1]+str(int(q[2])|(1<<25)),a) if re.search(r'i32 0, i64 \d+',a) else a.replace('!{','!{i32 0, i64 %d, '%(1<<25),1)
def join(t,cbs,srvs):
    """The pixel program's joined form and its row: [(what, register, word)], what 1 a raw buffer's address, 2 constants'."""
    L,b0,b1=body(t); T='\n'.join(L); md,e,sig,res,prop=meta(T); B=L[b0+1:b1]
    srv,uav,cbv,smp=lst(md,res); f=lambda m:[int(x) for x in re.match(r'!\{i32 \d+, .*? undef, !"[^"]*", i32 (\d+), i32 (\d+), i32 (-?\d+)',md[m]).groups()]
    lay=[];at=0;keep_s=[];keep_c=[]
    for m in lst(md,srv):
        sp,lo,n=f(m)
        if sp==1 and lo in srvs: lay.append((1,lo,at)); at+=2
        else: keep_s.append(m)
    for m in lst(md,cbv):
        sp,lo,n=f(m)
        if sp==1 and lo in cbs: lay.append((2,lo,at)); at+=2
        else: keep_c.append(m)
    if not lay: raise No('nothing of its own')
    if at>16: raise No('%d words'%at)
    insig,outs,pc=lst(md,sig); n,new,ins=element(md,insig,'RUN',True); val={}
    P=['  %%qa = call i32 @dx.op.loadInput.i32(i32 4, i32 %d, i32 0, i8 0, i32 undef)'%n,'  %qb = call %dx.types.Handle @dx.op.createHandleFromBinding(i32 217, %dx.types.ResBind { i32 0, i32 0, i32 3, i8 0 }, i32 0, i1 false)','  %qh = call %dx.types.Handle @dx.op.annotateHandle(i32 216, %dx.types.Handle %qb, %dx.types.ResourceProperties { i32 11, i32 0 })']
    for v in range((at+3)//4): P+=['  %%qo%d = add i32 %%qa, %d'%(v,16*v),'  %%qw%d = call %%dx.types.ResRet.i32 @dx.op.rawBufferLoad.i32(i32 139, %%dx.types.Handle %%qh, i32 %%qo%d, i32 undef, i8 15, i32 4)'%(v,v)]
    for x in range(at): P.append('  %%qv%d = extractvalue %%dx.types.ResRet.i32 %%qw%d, %d'%(x,x//4,x%4))
    where={(k,r):x for k,r,x in lay}; was={};N=[];k=0;conv={}
    for l in B:
        m=re.match(r'  (%\d+) = call %dx.types.Handle @dx.op.createHandleFromBinding\(i32 217, %dx.types.ResBind (?:\{ i32 (\d+), i32 (\d+), i32 (\d+), i8 (\d+) \}|zeroinitializer), ',l)
        if m:
            key=({0:1,2:2}.get(int(m[5] or 0)),int(m[2] or 0))
            if int(m[4] or 0)==1 and key in where:
                N.append('  %s = call %%dx.types.Handle @dx.op.createHandleFromHeap(i32 218, i32 %%qv%d, i1 false, i1 false)'%(m[1],where[key])); was[m[1]]=(key[0],where[key]); continue
        m=re.match(r'  (%\d+) = call %dx.types.Handle @dx.op.annotateHandle\(i32 216, %dx.types.Handle (%\d+), ',l)
        if m and m[2] in was: was[m[1]]=was[m[2]]; N.append('  %s = call %%dx.types.Handle @dx.op.annotateHandle(i32 216, %%dx.types.Handle %s, %%dx.types.ResourceProperties { i32 11, i32 0 })'%(m[1],m[2])); continue
        m=re.match(r'  (%\d+) = call %dx.types.CBufRet.(i32|f32) @dx.op.cbufferLoadLegacy.(?:i32|f32)\(i32 59, %dx.types.Handle (%\d+), i32 (\S+)\)',l)
        if m and m[3] in was:
            o='%%qv%d'%(was[m[3]][1]+1)
            if m[4][0]=='%': N+=['  %%qs%d = shl i32 %s, 4'%(k,m[4]),'  %%qq%d = add i32 %s, %%qs%d'%(k,o,k)]
            else: N.append('  %%qq%d = add i32 %s, %d'%(k,o,16*int(m[4])))
            conv[m[1]]=m[2]; N.append('  %s = call %%dx.types.ResRet.%s @dx.op.rawBufferLoad.%s(i32 139, %%dx.types.Handle %s, i32 %%qq%d, i32 undef, i8 15, i32 4)'%(m[1],m[2],m[2],m[3],k)); k+=1; continue
        m=re.match(r'  (%\d+) = extractvalue %dx.types.CBufRet.(?:i32|f32) (%\d+), (\d)',l)
        if m and m[2] in conv: N.append('  %s = extractvalue %%dx.types.ResRet.%s %s, %s'%(m[1],conv[m[2]],m[2],m[3])); continue
        m=re.search(r'@dx.op.(\w+)[.\w]*\(i32 (\d+), %dx.types.Handle (%\d+)',l)
        if m and m[3] in was:
            q=re.match(r'(  %\d+ = call \S+ @dx.op.rawBufferLoad\.\w+\(i32 139, %dx.types.Handle %\d+, i32 )(\S+)(, i32 undef.*)$',l)
            if not q or was[m[3]][0]!=1: raise No('used by '+m[1])
            N+=['  %%qq%d = add i32 %s, %%qv%d'%(k,q[2],was[m[3]][1]+1),q[1]+'%%qq%d'%k+q[3]]; k+=1; continue
        N.append(l)
    ch={insig:ins}; heap_flag(md,prop,ch); ks=keep_s+['!9001']; num=lambda ms,o:[(m,re.sub(r'^!\{i32 \d+,','!{i32 %d,'%i,md[m])) for i,m in enumerate(ms) if m!='!9001']
    for m,v in num(keep_s,0)+num(keep_c,0): ch[m]=v
    ch[srv if srv!='null' else res]=ch.get(srv,'') if srv=='null' else '!{'+', '.join(ks)+'}'
    if srv=='null': new.append('!9002 = !{!9001}'); srv='!9002'; ch.pop('null',None)
    ch[res]='!{%s, %s, %s, %s}'%(srv,uav,'!9003' if keep_c else 'null',smp)
    if keep_c: new.append('!9003 = !{%s}'%', '.join(keep_c))
    new.append('!9001 = !{i32 %d, %%struct.ByteAddressBuffer* undef, !"", i32 3, i32 0, i32 1, i32 11, i32 0, null}'%len(keep_s))
    return close(L,b0,b1,P+N,new,ch),lay
def mesh(t,row):
    """A joined mesh program's text (join_ms.py), which hands on as well where its draw's pixel row lies: behind the 16 rows of the mesh programs."""
    L,b0,b1=body(t); T='\n'.join(L); md,e,sig,res,prop=meta(T); B=L[b0+1:b1]; _,outs,_=lst(md,sig); n,new,o=element(md,outs,'RUN',False)
    pos=next((i for i,m in enumerate(lst(md,outs)) if '!"SV_Position"' in md[m]),None)
    if pos is None: raise No('no position')
    k=max(i for i,l in enumerate(B) if re.match(r'  %jk\d+ = ',l)); last=re.match(r'  (%jk\d+)',B[k])[1]; N=[];c=0
    at=next(i for i,l in enumerate(B) if l.startswith('  %jo = '))
    for i,l in enumerate(B):
        N.append(l)
        if i==at: N+=['  %%ka = shl i32 %s, 6'%last,'  %%kb = add i32 %%ka, %d'%(64+16*row)]
        m=re.match(r'  call void @dx.op.storeVertexOutput.f32\(i32 171, i32 %d, i32 0, i8 0, float \S+, i32 (\S+)\)'%pos,l)
        if m: N.append('  call void @dx.op.storeVertexOutput.i32(i32 171, i32 %d, i32 0, i8 0, i32 %%kb, i32 %s)'%(n,m[1])); c+=1
    if not c: raise No('no position written')
    return close(L,b0,b1,N,new,{outs:o})
