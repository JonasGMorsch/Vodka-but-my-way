"""12/26: selections between rows of a buffer, all loaded beforehand, made one load at a selected address (DXIL text). one_row.py <in.ll> [<out.dxil>]: says what it finds, or writes and compiles it.
As a module: change(text) -> (text, [(rows, parts)])"""
import re,sys; sys.path.insert(0,'@WORK@/victory-cache/scripts')
def names(t):
    i=t.index('define void @main'); j=t.index('\n}\n',i); b=t[i:j]
    if re.search(r'%\d+ = ',b): b=re.sub(r'%(\d+)\b',r'%n\1',b); b=re.sub(r'; <label>:(\d+)[^\n]*',r'n\1:',b)
    if re.search(r'%n0\b',b) and '\nn0:' not in b: b=b.replace('{\n','{\nn0:\n',1)
    return t[:i]+b+t[j:]
def change(t,least=3):
    t=names(t.replace('\r','')); i=t.index('define void @main'); j=t.index('\n}\n',i); L=t[i:j].split('\n'); de={}; us={}
    for k,l in enumerate(L):
        m=re.match(r'  (%[\w.]+) = (.*)',l); body=m[2] if m else l
        if m: de[m[1]]=(k,m[2].split('  ;')[0])
        for x in set(re.findall(r'%[a-z][\w.]*',body)): us.setdefault(x,[]).append(k)
    blk=[]; b=0
    for l in L:
        if re.match(r'[\w.]+:',l): b+=1
        blk.append(b)
    LD=re.compile(r'call (%dx\.types\.ResRet\.\w+) @dx\.op\.rawBufferLoad\.(\w+)\(i32 139, %dx\.types\.Handle (%[\w.]+), i32 (%[\w.]+|\d+), i32 undef, i8 (\d+), i32 4\)')
    # bound as read only? (class 0 of createHandleFromBinding behind annotateHandle; heap handles by their kind are left out)
    def leaf(v):
        d=de.get(v); 
        if not d: return None
        m=re.match(r'bitcast (float|i32) (%[\w.]+) to',d[1])
        if m: r=leaf(m[2]); return r and r[:2]+(r[2]+1,)
        m=re.match(r'extractvalue \S+ (%[\w.]+), (\d)',d[1])
        if not m or m[1] not in de: return None
        q=LD.match(de[m[1]][1]); return (m[1],int(m[2]),0) if q else None
    SEL=re.compile(r'select i1 (%[\w.]+), (float|i32) (\S+), \2 (\S+)$')
    roots={}
    for v,(k,s) in de.items():
        m=SEL.match(s)
        if not m: continue
        # a root: some reader is not a selection of this chain in the same block
        if all(SEL.match(L[u].split(' = ',1)[-1].split('  ;')[0]) and L[u].split('  ;')[0].endswith(' '+v) and blk[u]==blk[k] for u in us.get(v,[])) and us.get(v): continue
        conds=[]; leaves=[]; x=v
        while True:
            d=de.get(x); m=d and SEL.match(d[1])
            if not m or blk[d[0]]!=blk[k]: break
            conds.append(m[1]); leaves.append(leaf(m[3])); x=m[4]
        leaves.append(leaf(x))
        if len(conds)<least-1 or any(l is None for l in leaves) or len({l[1] for l in leaves})!=1 or len({l[2] for l in leaves})!=1: continue
        ld=[LD.match(de[l[0]][1]) for l in leaves]
        if len({q[3] for q in ld})!=1 or len({q[2] for q in ld})!=1 or len({l[0] for l in leaves})<least: continue
        roots.setdefault((blk[k],tuple(conds),tuple(l[0] for l in leaves)),[]).append((k,v,leaves[0][1],leaves[0][2]))
    ins={}; ren={}; found=[]; n=[0]
    for (b,conds,loads),R in roots.items():
        at=min(r[0] for r in R); out=[]; Q=[LD.match(de[l][1]) for l in loads]; mask=0
        def new(s): n[0]+=1; v='%%o.%d'%n[0]; out.append('  %s = %s'%(v,s)); return v
        def mux(vals,ty='i32'):
            x=vals[-1]
            for c,v in reversed(list(zip(conds,vals))):
                if v!=x: x=new(f'select i1 {c}, {ty} {v}, {ty} {x}')
            return x
        PAT=re.compile(r'%[\w.]+|(?<![\w%.@])\d+(?![\w.])')
        def shape(v): d=de.get(v); return PAT.sub('#',d[1]) if d and re.match(r'(add|sub|or|and|mul|shl|lshr) i32 |call i32 @dx\.op\.binary\.i32',d[1]) else None
        def unify(vals):
            if len(set(vals))==1: return vals[0]
            if all(re.fullmatch(r'\d+',v) for v in vals): return mux(vals)
            sh=[shape(v) for v in vals]
            if None in sh or len(set(sh))!=1: return mux(vals)
            ops=[PAT.findall(de[v][1]) for v in vals]; u=[unify(list(c)) for c in zip(*ops)]; it=iter(u); return new(PAT.sub(lambda m:next(it),de[vals[0]][1]))
        ad=[q[4] for q in Q]; cls={}
        for a in ad: cls.setdefault(shape(a) or a,[]).append(a)
        val=list(ad)
        for sh,g in cls.items():
            if len(set(g))<2: continue
            f=g[0]; u=unify([a if (shape(a) or a)==sh else f for a in ad]); val=[u if (shape(a) or a)==sh else x for a,x in zip(ad,val)]
        a=mux(val); 
        for r in R: mask|=1<<r[2]
        full=max(int(q[5]) for q in Q); ld=new(f'call {Q[0][1]} @dx.op.rawBufferLoad.{Q[0][2]}(i32 139, %dx.types.Handle {Q[0][3]}, i32 {a}, i32 undef, i8 {full}, i32 4)')
        el='float' if Q[0][2]=='f32' else 'i32'
        for k,v,comp,bc in R:
            e=new(f'extractvalue {Q[0][1]} {ld}, {comp}')
            if bc: e=new(f'bitcast {el} {e} to '+('i32' if el=='float' else 'float'))
            ren[v]=e
        ins.setdefault(at,[]).extend(out); found.append((len(set(loads)),len(R),at))
    o=[]
    for k,l in enumerate(L):
        if k in ins: o+=ins[k]
        m=re.match(r'  (%[\w.]+) = ',l)
        if ren: l=re.sub(r'%[a-z][\w.]*',lambda m:ren.get(m[0],m[0]),l) if not(m and m[1] in ren) else l
        o.append(l)
    return t[:i]+'\n'.join(o)+t[j:],found
if __name__=='__main__':
    t=open(sys.argv[1],encoding='utf-8',errors='replace').read(); t,f=change(t); print(sys.argv[1].split('/')[-1],'(rows, parts, line):',f)
    if len(sys.argv)>2:
        import dxasm,regs; o=sys.argv[2]; open(o.replace('.dxil','.ll'),'w').write(t); open(o,'wb').write(dxasm.sign(dxasm.assemble(t))); r=regs.compile(o,keep=True); print({q:r.get(q) for q in('wave','v','s','scr','isa','threads','why') if q in r})
