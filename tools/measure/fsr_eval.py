"""12/29: runs FSR's network programs once with what never changes known (the slice, the weights, every count), and writes down only what is left: no loops, no
arrays, no fetched weights. Whole numbers only are worked out here, so the same picture comes out to the last bit.
usage: fsr_eval.py <out folder> [hash ...]"""
import sys,os,re,struct,time
sys.path.insert(0,'@WORK@/victory-cache/scripts'); import dxopt,dxasm as A
OWN='@WORK@/victory-cache/fsr/own/'; W=open(OWN+'read-1.bin','rb').read()
def s32(v): return (v+2**31)%2**32-2**31
u=lambda v:v%2**32
INT={'add':lambda a,b:a+b,'sub':lambda a,b:a-b,'mul':lambda a,b:a*b,'and':lambda a,b:a&b,'or':lambda a,b:a|b,'xor':lambda a,b:a^b,'shl':lambda a,b:a<<(b&31),'lshr':lambda a,b:u(a)>>(b&31),'ashr':lambda a,b:a>>(b&31),'sdiv':lambda a,b:abs(a)//abs(b)*(1 if (a<0)==(b<0) else -1)}
CMP={'eq':lambda a,b:a==b,'ne':lambda a,b:a!=b,'ugt':lambda a,b:u(a)>u(b),'uge':lambda a,b:u(a)>=u(b),'ult':lambda a,b:u(a)<u(b),'ule':lambda a,b:u(a)<=u(b),'sgt':lambda a,b:a>b,'sge':lambda a,b:a>=b,'slt':lambda a,b:a<b,'sle':lambda a,b:a<=b}
isc=lambda x:re.fullmatch(r'-?\d+|true|false',x) is not None
num=lambda x:1 if x=='true' else 0 if x=='false' else int(x)
class Stop(Exception): pass
def run(text,zero=True,keep=('bias',)):
    head,rest=text.split('define void',1); sig,rest=rest.split('{\n',1); body,tail=rest.split('\n}',1)
    blocks={}; cur='%0'; blocks[cur]=[]
    for l in body.split('\n'):
        m=re.match(r'; <label>:(\d+)|([\w.]+):(\s|$)',l)
        if m: cur='%'+(m.group(1) or m.group(2)); blocks[cur]=[]; continue
        l=re.sub(r'\s*;.*$','',l).strip(); l=re.sub(r', !(tbaa|llvm\.loop|noalias|alias\.scope|dbg|range|dx\.precise) !\d+','',l)
        if l: blocks[cur].append(l)
    val={}; mem={}; ptr={}; out=[]; memo={}; n=[0]; load={}
    table=[None]; wrote=[0]
    lit=lambda a:struct.unpack_from('<i',W,a)[0]
    def fetch(a):
        q='call %%dx.types.ResRet.i32 @dx.op.rawBufferLoad.i32(i32 139, %%dx.types.Handle %s, i32 %d, i32 undef, i8 15, i32 4)'%(table[0],a&~15)
        emit('#q',q); emit('#v','extractvalue %%dx.types.ResRet.i32 %s, %d'%(val['#q'],(a&15)//4)); return val['#v']
    def R(s,first=False):
        s=re.sub(r'%[\w.]+',lambda m:val.get(m.group(0),m.group(0)),s)
        if '@W' in s:
            m=re.match(r'(call i32 @dx\.op\.dot4AddPacked\.i32\(i32 163, i32 )@W(\d+)(,.*)',s)
            if m and 'bias' in keep: s=m.group(1)+fetch(int(m.group(2)))+m.group(3)
            if m or 'dot4AddPacked' in s:
                if 'weights' in keep: s=re.sub(r'@W(\d+)',lambda m:fetch(int(m.group(1))),s)
            s=re.sub(r'@W(\d+)',lambda m:str(lit(int(m.group(1)))),s)
        return s
    def emit(r,s,pure=True):
        if pure and s in memo: val[r]=memo[s]; return
        n[0]+=1; k='%%v%d'%n[0]; out.append('  %s = %s'%(k,s)); val[r]=k
        if pure: memo[s]=k
    def do(l):
        m=re.match(r'(%\S+) = (.*)',l)
        if m:
            r,s=m.group(1),m.group(2); s0=s
            if s.startswith('alloca'): mem[r]={}; ptr[r]=(r,0); return
            if s.startswith('getelementptr'):
                q=R(s); m=re.match(r'getelementptr (?:inbounds )?\[\d+ x \S+\], \[\d+ x \S+\]\* (\S+), i32 0, i32 (\S+)$',re.sub(re.escape(re.search(r'\* (%\S+),',s).group(1)),re.search(r'\* (%\S+),',s).group(1),q))
                base=re.search(r'\* (%\S+),',s).group(1); at=q.rsplit(' ',1)[1]
                if not isc(at): raise Stop('array place not known: '+q)
                ptr[r]=(base,num(at)); return
            if s.startswith('load '):
                p=re.search(r'\* (%\S+?)(,|$)',s).group(1); b,i=ptr[p]
                if i not in mem[b]: raise Stop('array read before written')
                val[r]=mem[b][i]; return
            s=R(s)
            m=re.match(r'(add|sub|mul|and|or|xor|shl|lshr|ashr|sdiv)( nuw| nsw| exact)* i32 (\S+), (\S+)$',s)
            if m:
                o,a,b=m.group(1),m.group(3),m.group(4)
                if isc(a) and isc(b): val[r]=str(s32(INT[o](num(a),num(b)))); return
                if isc(a) and o in('add','mul','and','or','xor'): a,b=b,a
                if b=='0' and o in('add','sub','or','xor','shl','lshr','ashr'): val[r]=a; return
                if b=='0' and o in('and','mul'): val[r]='0'; return
                if b=='1' and o=='mul': val[r]=a; return
                emit(r,'%s i32 %s, %s'%(o,a,b)); return
            m=re.match(r'(and|or|xor) i1 (\S+), (\S+)$',s)
            if m and isc(m.group(2)) and isc(m.group(3)): val[r]='true' if INT[m.group(1)](num(m.group(2)),num(m.group(3))) else 'false'; return
            m=re.match(r'icmp (\w+) i32 (\S+), (\S+)$',s)
            if m and isc(m.group(2)) and isc(m.group(3)): val[r]='true' if CMP[m.group(1)](num(m.group(2)),num(m.group(3))) else 'false'; return
            m=re.match(r'select i1 (true|false), \S+ (\S+), \S+ (\S+)$',s)
            if m: val[r]=m.group(2) if m.group(1)=='true' else m.group(3); return
            m=re.match(r'call i32 @dx\.op\.(threadId|groupId)\.i32\(i32 9[34], i32 2\)',s)
            if m and zero: val[r]='0'; return
            m=re.match(r'call i32 @dx\.op\.tertiary\.i32\(i32 4[89], i32 (\S+), i32 (\S+), i32 (\S+)\)$',s)
            if m:
                a,b,c=m.groups()
                if isc(a) and isc(b):
                    k=s32(num(a)*num(b))
                    if isc(c): val[r]=str(s32(k+num(c)))
                    elif k==0: val[r]=c
                    else: emit(r,'add i32 %s, %d'%(c,k))
                    return
            m=re.match(r'call i32 @dx\.op\.binary\.i32\(i32 (3[789]|40), i32 (\S+), i32 (\S+)\)$',s)
            if m and isc(m.group(2)) and isc(m.group(3)):
                a,b=num(m.group(2)),num(m.group(3)); val[r]=str({'37':max(a,b),'38':min(a,b),'39':s32(max(u(a),u(b))),'40':s32(min(u(a),u(b)))}[m.group(1)]); return
            m=re.match(r'call i32 @dx\.op\.dot4AddPacked\.i32\(i32 163, i32 (\S+), i32 (\S+), i32 (\S+)\)$',s)
            if m and '0' in m.groups()[1:]: val[r]=m.group(1); return
            if '@dx.op.createHandle(' in s:
                emit(r,s)
                if 'i8 0, i32 ' in s and ', i32 21, i1 false' in s: table[0]=val[r]
                return
            m=re.match(r'call %dx\.types\.ResRet\.i32 @dx\.op\.rawBufferLoad\.i32\(i32 139, %dx\.types\.Handle (\S+), i32 (\S+), i32 undef',s)
            if m:
                if m.group(1)==table[0]:
                    if isc(m.group(2)): load[r]=num(m.group(2)); val[r]=r; return
                    raise Stop('weight place not known')
                emit(r,s,pure=not wrote[0]); return
            m=re.match(r'extractvalue %dx\.types\.ResRet\.i32 (\S+), (\d)',s)
            if m and m.group(1) in load: val[r]='@W%d'%(load[m.group(1)]+4*int(m.group(2))); return
            emit(r,s,pure='rawBufferLoad' not in s and 'atomic' not in s and 'textureLoad' not in s or 'extractvalue' in s); return
        if l.startswith('store '):
            m=re.match(r'store \S+ (\S+), \S+ (%\S+?)(,|$)',l); b,i=ptr[m.group(2)]; mem[b][i]=val.get(m.group(1),m.group(1)); return
        if l.startswith('call void'): wrote[0]=1; out.append('  '+R(l)); return
        raise Stop('not known: '+l)
    def after(b):
        l=blocks[b][-1]; return re.findall(r'label (%[\w.]+)',l)
    def reach(b,without=None):
        s=[b] if b!=without else []
        for x in s:
            for y in after(x):
                if y not in s and y!=without: s.append(y)
        return s
    def both(cond,a,b,prev):
        """A choice that is not known, of plain sums only: both ways are worked out, and the join picks."""
        ra,rb=reach(a),reach(b); names=list(blocks); join=min((x for x in ra if x in rb and not any(blocks[y][-1]=='ret void' for q in(a,b) for y in reach(q,x))),key=lambda x:-len(reach(x)))
        def walk(x,fr):
            if x==join:
                r={}
                for l in blocks[join]:
                    m=re.match(r'(%\S+) = phi (\S+) (.*)',l)
                    if not m: break
                    for v,f in re.findall(r'\[ (\S+), (%\S+) \]',m.group(3)):
                        if f==fr: r[m.group(1)]=(m.group(2),val.get(v,v))
                return r
            for l in blocks[x][:-1]:
                if not re.match(r'(%\S+) = (extractvalue|icmp|add|sub|mul|and|or|xor|shl|lshr|ashr|select|trunc|zext|sext)\b',l): raise Stop('a choice with work in it: %s (from %s %s to %s, at %s)'%(l,a,b,join,x))
                do(l)
            l=blocks[x][-1]
            if l.startswith('br label'): return walk(after(x)[0],x)
            c=re.match(r'br i1 (\S+),',l).group(1); c=val.get(c,c); p,q=after(x)
            return pick(c,walk(p,x),walk(q,x))
        def pick(c,p,q):
            r={}
            for k in p:
                ty,v=p[k]; w=q[k][1]
                if isc(c): r[k]=(ty,v if c=='true' else w); continue
                if v==w: r[k]=(ty,v); continue
                n[0]+=1; o='%%v%d'%n[0]; f=lambda z: fetch(int(z[2:])) if z.startswith('@W') else z; out.append('  %s = select i1 %s, %s %s, %s %s'%(o,c,ty,f(v),ty,f(w))); r[k]=(ty,o)
            return r
        r=pick(cond,walk(a,prev),walk(b,prev))
        for k,(ty,v) in r.items(): val[k]=v
        return join,len(r)
    here,prev='%0',None; steps=0; ends=[]; joined=0
    while True:
        B=blocks[here]; phis={}; skip=joined; joined=0
        for l in B[skip:] if not skip else []:
            m=re.match(r'(%\S+) = phi \S+ (.*)',l)
            if not m: break
            for v,fr in re.findall(r'\[ (\S+), (%\S+) \]',m.group(2)):
                if fr==prev: phis[m.group(1)]=val.get(v,v)
            assert m.group(1) in phis,(l,prev)
        val.update(phis)
        for l in B[max(skip,len(phis)):]:
            steps+=1
            if l.startswith('br label'): prev,here=here,l.split()[2]; break
            if l.startswith('br i1'):
                m=re.match(r'br i1 (\S+), label (\S+), label (\S+)$',R(re.sub(r'label %','label @',l)).replace('label @','label %')); c,a,b=m.groups()
                if isc(c): prev,here=here,(a if c=='true' else b); break
                over=[x for x in(a,b) if blocks[x]==['ret void']]
                if len(over)!=1:
                    j,joined=both(c,a,b,here); prev,here=here,j; break
                k=len(ends); ends.append(k); go='go%d'%k
                out.append('  br i1 %s, label %%%s, label %%%s\n\n%s:'%(c,'end' if a==over[0] else go,'end' if b==over[0] else go,go)); prev,here=here,(b if a==over[0] else a); break
            if l=='ret void': out.append('  br label %end\n\nend:\n  ret void' if ends else '  ret void'); break
            do(l)
        else: raise Stop('a block without an end')
        if l=='ret void': break
    t=head+'define void'+sig+'{\n'+'\n'.join(out)+'\n}'+tail
    for f in set(re.findall(r'^declare .*@([\w.]+)\(',t,re.M)):
        if t.count('@'+f+'(')==1: t=re.sub(r'^declare .*@'+re.escape(f)+r'\(.*\n','',t,flags=re.M)
    return t,steps
def count(t): return {k:len(re.findall(p,t)) for k,p in dict(loads=r'= call .*rawBufferLoad',dots='= call .*dot4Add',stores='call void .*rawBufferStore',lines='\n').items()}
def strip(t):
    for f in set(re.findall(r'^declare .*@([\w.]+)\(',t,re.M)):
        if t.count('@'+f+'(')==1: t=re.sub(r'^declare .*@'+re.escape(f)+r'\(.*\n','',t,flags=re.M)
    return t
def clean(t,ps=['-dce','-adce']): return strip(dxopt.run(A.assemble(strip(t)),ps+['-S'])[1])
def one(h,O,keep=('bias',),quant=True):
    try:
        t,steps=run(dxopt.run(open(OWN+h+'.dxil','rb').read(),['-S'])[1],True,keep); t=clean(t)
        if quant: import fsr_quant; t,said=fsr_quant.rewrite(t); t=clean(t); print(h,said)
        for f in set(re.findall(r'^declare .*@([\w.]+)\(',t,re.M)):
            if t.count('@'+f+'(')==1: t=re.sub(r'^declare .*@'+re.escape(f)+r'\(.*\n','',t,flags=re.M)
        open('%s/%s.ll'%(O,h),'w').write(t); b=A.sign(A.assemble(t)); open('%s/%s.dxil'%(O,h),'wb').write(b); return h,steps,count(t),len(b)
    except Stop as e: return h,'stopped',str(e)[:300]
    except BaseException as e: return h,'FAILED',repr(e)[:700]
if __name__=='__main__':
    O=sys.argv[1]; os.makedirs(O,exist_ok=True); mode=[a for a in sys.argv[2:] if a[0]=='-']
    keep=[a[6:] for a in mode if a.startswith('-keep-')] or (['bias'] if '-none' not in mode else [])
    for h in sys.argv[2:]:
        if h[0]!='-': print(*one(h,O,keep,'-noquant' not in mode),flush=True)
