"""12/29: FSR's last pass makes four pixels at once, and each reads its 3x3 pixels of the small picture and takes their logarithms for itself: 36 texels, 9 to 16 of
them different. Which are the same depends only on where the camera stands within a pixel, the same for all of a frame: a way through for each of the four cases, and
AMD's own for anything else. usage: as a module, share(text) -> text"""
import re,sys
PURE=re.compile(r'^(add|sub|mul|shl|lshr|ashr|and|or|xor|icmp|fcmp|select|uitofp|sitofp|fptosi|fptoui|fpext|fptrunc|fadd|fsub|fmul|fdiv|extractvalue)\b|^call [^@]*@dx\.op\.(rawBufferLoad|threadIdInGroup|unary|binary|tertiary|dot4AddPacked|dot\d|textureLoad|cbufferLoadLegacy|threadId|groupId|createHandle)\b')
def share(t):
    pre,rest=t.split('define void',1); body,tail=rest.split('\n}',1); L=body.split('\n'); D={}; at={}; block={}; cur='%0'; order=[cur]
    for i,l in enumerate(L):
        m=re.match(r'; <label>:(\d+)|([\w.]+):(\s|$)',l)
        if m: cur='%'+(m.group(1) or m.group(2)); order.append(cur)
        m=re.match(r'\s+(%\S+) = (.*)',l)
        if m: D[m.group(1)]=re.sub(r'\s*;.*$','',m.group(2)); at[m.group(1)]=i; block[m.group(1)]=cur
    ops=lambda v:[x for x in re.findall(r'%[\w.]+',D[v]) if x in D]
    base=[v for v in D if re.match(r'fptosi float (\S+) to i32',D[v]) and '(i32 26,' in D.get(re.match(r'fptosi float (\S+) to i32',D[v]).group(1),'') and 'uitofp' in ' '.join(D.get(x,'') for a in ops(ops(v)[0]) for b in ops(a) for x in [b]+ops(b))]
    assert len(base)==4,(len(base),[D[b] for b in base])
    x0,y0,x1,y1=base[0],base[1],None,None
    # the four pixels' filtered colours: a sum of what the texels gave, over the sum of the weights
    tex=[v for v in D if '@dx.op.textureLoad.f32(' in D[v] and 'i32 0, i32 0, i32 0,' not in D[v]]; assert len(tex)==36,len(tex)
    down={}
    for i,l in enumerate(L):
        m=re.match(r'\s+(%\S+) = (.*)',l)
        if m:
            for x in set(re.findall(r'%[\w.]+',m.group(2))): down.setdefault(x,[]).append(m.group(1))
    reach=set(); todo=list(tex)
    while todo:
        v=todo.pop()
        for u in down.get(v,[]):
            if u in reach: continue
            reach.add(u)
            if not D[u].startswith('fdiv'): todo.append(u)
    goal=sorted([v for v in reach if D[v].startswith('fdiv')],key=lambda v:at[v]); assert len(goal)==12,(len(goal),[D[g] for g in goal])
    B=block[tex[0]]; since=order.index(B)
    need=set(); todo=list(goal)
    while todo:
        v=todo.pop()
        if v in need or order.index(block[v])<since or D[v].startswith("phi "): continue
        assert PURE.match(D[v]),D[v]
        need.add(v); todo+=ops(v)
    var=set(base)
    for v in sorted(need,key=lambda v:at[v]):
        if any(x in var for x in ops(v)): var.add(v)
    # which is the other column, which the other row: the one the second pixel takes, the one the third
    third=[v for v in D if v in need and '@dx.op.textureLoad.f32(' in D[v]]; coord=lambda v:re.search(r'i32 66, %dx\.types\.Handle \S+, i32 0, i32 (\S+), i32 (\S+),',D[v]).groups()
    def root(v):
        s={v}; todo=[v]
        while todo:
            for x in ops(todo.pop()):
                if x not in s: s.add(x); (todo.append(x) if x not in base else None)
        return [b for b in base if b in s][0]
    xs=[root(coord(v)[0]) for v in tex]; ys=[root(coord(v)[1]) for v in tex]
    assert xs[:9]==[x0]*9 and ys[:9]==[y0]*9; x1,y1=xs[9],ys[18]; assert xs==[x0]*9+[x1]*9+[x0]*9+[x1]*9 and ys==[y0]*18+[y1]*18,(xs,ys)
    i0=[i for i,l in enumerate(L) if re.match(r'; <label>:%s\b'%B[1:],l) or l.startswith(B[1:]+':')][0]; i1=next(i for i in range(i0+1,len(L)) if re.match(r'\s+br ',L[i]))
    here=[v for v in need if v not in var or v in base]; early=[v for v in here if order.index(block[v])>=order.index(B)]
    n=[0]
    def way(k,known):
        """The part that hangs on the four places, with what is known of them put in."""
        name={}; memo={}; out=[]; val={}
        S=lambda s:re.sub(r'%[\w.]+',lambda m:val.get(m.group(0),m.group(0)),s)
        for v in sorted(var-set(base),key=lambda v:at[v]):
            m=re.fullmatch(r'add( nuw| nsw)* i32 (%\S+), (-?\d+)',D[v])
            if known and m and m.group(2) in known:
                b,d=known[m.group(2)]; c=d+int(m.group(3)); s='add i32 %s, %d'%(b,c)
                if c==0: val[v]=b; continue
            else:
                s=S(D[v])
                if known:
                    for q,(b,d) in known.items():
                        if q!=b or d: s=re.sub(re.escape(q)+r'(?![\w.])',lambda m:add(b,d,memo,out,k),s)
            if known and s in memo: val[v]=memo[s]; continue
            n[0]+=1; r='%%w%d'%n[0]; out.append('  %s = %s'%(r,s)); val[v]=r; memo[s]=r
        return out,[val[g] for g in goal]
    def add(b,d,memo,out,k):
        if not d: return b
        s='add i32 %s, %d'%(b,d)
        if s not in memo: n[0]+=1; memo[s]='%%w%d'%n[0]; out.append('  %s = %s'%(memo[s],s))
        return memo[s]
    new=[l for l in L[i0:i1] if not (re.match(r'\s+(%\S+) = ',l) and re.match(r'\s+(%\S+) = ',l).group(1) in need and re.match(r'\s+(%\S+) = ',l).group(1) not in early)]
    done=set(goal); late=[]
    for l in new[1:]:
        m=re.match(r'\s+(%\S+) = ',l)
        if m and any(x in done for x in ops(m.group(1))): done.add(m.group(1)); late.append(l)
    first=[l for l in new if l not in late]
    head=first+['  %s = %s'%(v,D[v]) for v in sorted(early,key=lambda v:at[v]) if at[v]>=i1]
    head+=['  %%cx = sub i32 %s, %s'%(x1,x0),'  %%cy = sub i32 %s, %s'%(y1,y0),'  %cb = or i32 %cx, %cy','  %ck = icmp ult i32 %cb, 2','  br i1 %ck, label %known, label %own','','known:','  %c0 = icmp eq i32 %cx, 0','  %c1 = icmp eq i32 %cy, 0','  br i1 %c1, label %row0, label %row1','','row0:','  br i1 %c0, label %p00, label %p10','','row1:','  br i1 %c0, label %p01, label %p11','']
    ends=[]
    for nm,kn in dict(p00=(0,0),p10=(1,0),p01=(0,1),p11=(1,1),own=None).items():
        o,g=way(nm,None if kn is None else {x0:(x0,0),y0:(y0,0),x1:(x0,kn[0]),y1:(y0,kn[1])}); head+=[nm+':']+o+['  br label %joined','']; ends.append((nm,g))
    head+=['joined:']+['  %s = phi float %s'%(g,', '.join('[ %s, %%%s ]'%(e[1][i],e[0]) for e in ends)) for i,g in enumerate(goal)]+late
    rest=[l for l in L[i1:] if not (re.match(r'\s+(%\S+) = ',l) and re.match(r'\s+(%\S+) = ',l).group(1) in need)]
    rest=[re.sub(r'(\[ [^,\]]+, )%s \]'%re.escape(B),r'\1%joined ]',l) for l in rest]
    before=[l for l in L[:i0]]
    return named(pre+'define void'+'\n'.join(before+head+rest)+'\n}'+tail)
def named(t):
    """Names in place of numbers, which have to stand in order."""
    pre,rest=t.split('define void',1); sig,rest=rest.split('{\n',1); body,tail=rest.split('\n}',1)
    body=re.sub(r'(?m)^; <label>:(\d+)',r'n\1:',body); body=re.sub(r'%0\b','%entry',body); body=re.sub(r'%(\d+)\b',r'%n\1',body)
    return pre+'define void'+sig+'{\nentry:\n'+body+'\n}'+tail
