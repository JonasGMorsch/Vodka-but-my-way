"""12/27: pairs of a mesh and a pixel program that hand each other the same numbers in fewer values of four (render/packed.rs reads the file).
usage: pack_values.py <pairs folder> <out.packed> <list.txt> [more lists]     only pairs that draw into 5 targets and more in the lists, with more than 4 values and fewer when packed"""
import re,sys,os,struct,subprocess,collections as C,concurrent.futures as F
import join_ms,join_ps,dxasm
from join_ps import No,meta,lst,body,close
DX=join_ms.DX; D=sys.argv[1] if len(sys.argv)>1 else ''
def text(name):
    p='%s/%s.ll'%(D,name)
    if not os.path.exists(p):
        q=p+'.%d'%os.getpid(); r=subprocess.run([DX,'-dumpbin',('%s/%s.dxil'%(D,name)).replace('/','\\')],capture_output=True,text=True,errors='replace').stdout; open(q,'w',encoding='utf8').write(r)
        try: os.replace(q,p)
        except PermissionError: return r
    return open(p,encoding='utf8').read()
EL=re.compile(r'!\{i32 (\d+), !"([^"]*)", i8 (\d+), i8 (\d+), (!\d+), i8 (\d+), i32 (\d+), i8 (\d+), i32 (-?\d+), i8 (-?\d+), (.*)\}$')
def elements(md,l):
    r=[]
    for m in lst(md,l):
        q=EL.match(md[m])
        if not q: raise No('an element: '+md[m][:90])
        ix=[int(x[4:]) for x in lst(md,q[5])]; r.append(dict(m=m,id=int(q[1]),name=q[2].upper(),type=int(q[3]),kind=int(q[4]),ix=ix,mode=int(q[6]),rows=int(q[7]),cols=int(q[8]),row=int(q[9]),col=int(q[10]),raw=md[m]))
    return r
LOAD=re.compile(r'^(  %\d+ = call \S+ @dx\.op\.loadInput\.\w+\(i32 4, i32 )(\d+)(, i32 )([^,]+)(, i8 )([^,]+)(, .*)$')
STORE=re.compile(r'^(  call void @dx\.op\.storeVertexOutput\.\w+\(i32 171, i32 )(\d+)(, i32 )([^,]+)(, i8 )([^,]+)(, .*)$')
def number(x,what):
    if not re.fullmatch(r'\d+',x): raise No('%s by a number that is not known'%what)
    return int(x)
def places(E): return {(e['name'],i,): (e,r) for e in E for r,i in enumerate(e['ix'])}
def rewrite(t,which,new,svrow,where,op,drop):
    """new: [(type, mode, columns, mask)] of the packed ones; where: {(id,row,col): (n,col)}"""
    L,b0,b1=body(t); T='\n'.join(L); md,e,sig,res,prop=meta(T); tup=lst(md,sig); E=elements(md,tup[which]); keep=[x for x in E if x['kind']!=0]; ids={x['id']:len(new)+i for i,x in enumerate(keep)}; B=[]
    for l in L[b0+1:b1]:
        m=op.match(l)
        if m:
            i=int(m[2])
            if i in ids: l=m[1]+str(ids[i])+m[3]+m[4]+m[5]+m[6]+m[7]
            else:
                w=where.get((i,number(m[4],'a row'),number(m[6],'a column')))
                if w is None:
                    if drop: continue
                    raise No('a number nobody hands on')
                l='%s%d%s0%s%d%s'%(m[1],w[0],m[3],m[5],w[1],m[7])
        elif which==0 and re.search(r'@dx\.op\.(eval\w+|attributeAtVertex)\.',l): raise No('values looked at in another way')
        B.append(l)
    add=[]; names=[]
    def moved(i,x):
        r=re.sub(r'^!\{i32 \d+,','!{i32 %d,'%(len(new)+i),x['raw']); k=(x['name'],tuple(x['ix']))
        return r if x['row']<0 else re.sub(r'(, i32 \d+, i8 \d+, i32 )-?\d+(, i8 -?\d+, (?:null|!\d+)\})$',lambda q:q[1]+str(svrow[k])+q[2],r)
    ch={x['m']:moved(i,x) for i,x in enumerate(keep)}
    for n,(ty,mode,cols,mask) in enumerate(new):
        a=9200+3*n; names.append('!%d'%a); add+=['!%d = !{i32 %d, !"PACKED", i8 %d, i8 0, !%d, i8 %d, i32 1, i8 %d, i32 %d, i8 0, %s}'%(a,n,ty,a+1,mode,cols,n,'!%d'%(a+2)),'!%d = !{i32 %d}'%(a+1,n),'!%d = !{i32 3, i32 %d}'%(a+2,mask)]
    # (The mask is what is read of it, or written. Without one the finished program says "never written", and the driver believes it: black surfaces, q18.)
    for x in keep: names.append(x['m'])
    if not names: raise No('nothing left')
    add.append('!9190 = !{%s}'%', '.join(names)); tup[which]='!9190'; ch[sig]='!{%s}'%', '.join(tup)
    # (Its table of what depends on which value goes by the old places: said anew for the new ones.)
    v=re.search(r'^!dx\.viewIdState = !\{(!\d+)\}',T,re.M)
    if v:
        w=[int(x) for x in re.findall(r'i32 (-?\d+)',md[v[1]])]; end=lambda row,x:4*(row+x['rows']-1)+x['col']+x['cols']; was=max([end(x['row'],x) for x in E if x['row']>=0]+[0])
        total=max([end(svrow[x['name'],tuple(x['ix'])],x) for x in keep if x['row']>=0]+[4*n+q[2] for n,q in enumerate(new)]+[0])
        if which==1:
            if len(w)!=3 or w[0] or w[2] or w[1]!=was: raise No('a table of dependencies of another kind: %s, %d'%(w[:3],was))
            w=[0,total,0]
        else:
            d=-(-w[1]//32)
            if w[0]!=was or len(w)!=2+d*was: raise No('a table of dependencies of another kind: %s, %d'%(w[:3],was))
            z=[0]*(d*total); by={x['id']:x for x in E}
            def put(to,old): z[d*to:d*to+d]=w[2+d*old:2+d*old+d]
            for (i,r,c),(n,k) in where.items(): put(4*n+k,4*(by[i]['row']+r)+by[i]['col']+c)
            for x in keep:
                if x['row']>=0:
                    for r in range(x['rows']):
                        for c in range(x['cols']): put(4*(svrow[x['name'],tuple(x['ix'])]+r)+x['col']+c,4*(x['row']+r)+x['col']+c)
            w=[total,w[1]]+z
        ch[v[1]]='!{[%d x i32] [%s]}'%(len(w),', '.join('i32 %d'%x for x in w))
    return close(L,b0,b1,B,add,ch)

def convert(mt,pt):
    mo=elements(meta(mt)[0],lst(meta(mt)[0],meta(mt)[2])[1]); pi=elements(meta(pt)[0],lst(meta(pt)[0],meta(pt)[2])[0]); H=places([e for e in mo if e['kind']==0]); TK={e['id']:e for e in pi if e['kind']==0}
    read=C.OrderedDict()
    for l in pt.split('\n'):
        m=LOAD.match(l)
        if m and int(m[2]) in TK: read[int(m[2]),number(m[4],'a row'),number(m[6],'a column')]=1
    old=sum(e['rows'] for e in mo if e['kind']==0); cl=C.OrderedDict()
    for i,r,c in sorted(read):
        e=TK[i]; h=H.get((e['name'],e['ix'][r]))
        if not h: raise No('a value nobody hands on')
        if h[0]['type']!=e['type']: raise No('a value of another kind')
        cl.setdefault((e['type'],e['mode']),[]).append(((i,r,c),(h[0]['id'],h[1],c)))
    new=[];wp={};wm={}
    for (ty,mode),v in cl.items():
        for k in range(0,len(v),4):
            part=v[k:k+4]
            for c,(p,m) in enumerate(part): wp[p]=(len(new),c); wm.setdefault(m,[]).append((len(new),c))
            new.append((ty,mode,len(part),(1<<len(part))-1))
    if any(len(x)>1 for x in wm.values()): raise No('a number that is read as two')
    svrow={};at=len(new)
    for e in mo+pi:
        k=(e['name'],tuple(e['ix']))
        if e['kind']!=0 and e['row']>=0 and k not in svrow: svrow[k]=at; at+=e['rows']
    if at>32: raise No('too many')
    if len(new)>=old: return old,len(new),None
    return old,len(new),(rewrite(mt,1,new,svrow,{k:v[0] for k,v in wm.items()},STORE,True),rewrite(pt,0,new,svrow,wp,LOAD,False))
def flow(t,which,op):
    """for each number: what stands at both ends, by the names of the finished program (its values renamed by the order they come in)"""
    L,b0,b1=body(t); md,e,sig,_,_=meta('\n'.join(L)); E={x['id']:x for x in elements(md,lst(md,sig)[which])}; out=[]
    for l in L[b0+1:b1]:
        m=op.match(l)
        if m: x=E[int(m[2])]; out.append(((x['name'],x['ix'][int(m[4])] if x['ix'] else 0,int(m[6])),l))
    return out
def check(mt,pt,mn,pn):
    """The same loads in the same order, each from the store of the same number of the mesh program (its text but for the place): said of both pairs by what they do, not by what was meant."""
    def stores(t):
        d=C.defaultdict(list)
        for k,l in flow(t,1,STORE): d[k].append(STORE.match(l)[7])
        return d
    a,b=stores(mt),stores(mn); x,y=flow(pt,0,LOAD),flow(pn,0,LOAD)
    if len(x)!=len(y): return 'other loads'
    for (k,l),(q,r) in zip(x,y):
        if LOAD.match(l)[1].split(' = ')[0]!=LOAD.match(r)[1].split(' = ')[0]: return 'another load'
        s=k[0].startswith('SV_')
        if s and k!=q: return 'a system value moved'
        if k in a and a[k]!=b.get(q): return 'number %s comes from elsewhere'%(k,)
        if k not in a and not s: return 'nobody writes %s'%(k,)
    f=lambda t,op:[l for l in '\n'.join(body(t)[0][body(t)[1]+1:body(t)[2]]).split('\n') if not op.match(l) and l.strip() and not l.startswith(';')]
    if f(mt,STORE)!=f(mn,STORE) or f(pt,LOAD)!=f(pn,LOAD): return 'something else changed'
def made(t):
    try: return dxasm.sign(dxasm.assemble(t))
    except SystemExit as e:
        q=re.search(r'Flags declared=(\d+), actual=(\d+)',str(e))
        if not q: raise
        return dxasm.sign(dxasm.assemble(t.replace('i64 '+q[1],'i64 '+q[2])))
def one(x):
    a,b=x
    try:
        mt,pt=text(a),text(b); old,new,r=convert(mt,pt)
        if old<=4 or not r: return x,old,new,None,'as few'
        m,p=made(r[0]),made(r[1]); T=[]
        for i,c in enumerate((m,p)):
            q='%s/t%d-%d.dxil'%(D,os.getpid(),i); open(q,'wb').write(c); T.append(subprocess.run([DX,'-dumpbin',q.replace('/','\\')],capture_output=True,text=True,errors='replace').stdout)
        why=check(r[0] and mt,pt,r[0],r[1])
        e=[elements(meta(t)[0],lst(meta(t)[0],meta(t)[2])[k]) for t,k in zip(T,(1,0))]; pk=[[(q['ix'],q['type'],q['mode'],q['cols'],q['row']) for q in z if q['name']=='PACKED'] for z in e]
        if not why and pk[0]!=pk[1]: why='the finished ones do not fit'
        return x,old,new,None if why else (m,p),why or ''
    except (No,join_ms.No,SystemExit,AssertionError,KeyError,IndexError) as e: return x,0,0,None,(type(e).__name__+' '+str(e))[:150]
if __name__=='__main__':
    want=set()
    for f in sys.argv[3:]:
        for l in open(f,encoding='utf8',errors='replace'):
            m=re.search(r' TO \[([^\]]*)\]',l); k=re.search(r'ms=(\w+) ps=(\w+)',l)
            if m and k and m[1].count(':Target')>=5: want.add((k[1],k[2]))
    J=C.OrderedDict()
    for l in open(D+'/pairs.txt'):
        a,b,kind,x,y=l.split()
        if (a,b) in want: J[x,y]=(a,b,kind)
    print(len(want),'pairs in the lists,',len(J),'of codes (usual and for many draws)')
    # (The compiler's library may end a worker: each pair has one of its own.)
    def alone(x):
        with F.ProcessPoolExecutor(1) as ex:
            try: return ex.submit(one,x).result()
            except Exception as e: return x,0,0,None,'the worker died: '+type(e).__name__
    with F.ThreadPoolExecutor(int(os.environ.get('N','32'))) as ex: R=list(ex.map(alone,J))
    W=C.Counter(re.sub(r'\d+','#',r[4])[:110] for r in R if not r[3]); good=[r for r in R if r[3]]; print(len(good),'packed;',dict(W)); print('values: %.1f -> %.1f'%(sum(r[1] for r in good)/max(len(good),1),sum(r[2] for r in good)/max(len(good),1)))
    at=16+64*len(good); rows=b''; codes=[]
    for (a,b),_,_,(m,p),_ in good:
        r=bytes.fromhex(a)+bytes.fromhex(b)
        for c in (m,p): c+=bytes(-len(c)%16); r+=struct.pack('<QQ',at,struct.unpack_from('<I',c,24)[0]); codes.append(c); at+=len(c)
        rows+=r
    open(sys.argv[2],'wb').write(b'PACKED1\0'+struct.pack('<Q',len(good))+rows+b''.join(codes)); print('written',at,'bytes')
