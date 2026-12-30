"""12/28: runs one group of a compute program (DXIL listing) thread by thread in Python, on made-up buffers, and says what it writes: to compare two forms of a program without a card.
usage: dxil_run.py <a.dxil> <b.dxil> <seeds> [first seed]     Loads are answered by what is asked for: floats of -2 to 2, small whole numbers, by a sum of buffer, offset and seed."""
import sys,re,struct,math,hashlib,random
sys.path.insert(0,'@WORK@/GTA6/PrivateBuildV8/prs/ports/scripts/improve/direct'); import dxasm
M=0xffffffff; import os; WIDE=bool(os.environ.get('WIDE')); MEM=os.environ.get('MEM')   # MEM=<file>: real memory (64 KB a buffer, nought beyond), written down with what a card needs for the same
def f2i(x):
    if x!=x: return 0x7fc00000
    try: return struct.unpack('<I',struct.pack('<f',x))[0]
    except OverflowError: return 0x7f800000 if x>0 else 0xff800000
def i2f(i): return struct.unpack('<f',struct.pack('<I',i&M))[0]
def sg(x): x&=M; return x-(1<<32) if x>>31 else x
def fdiv(a,b):
    try: return a/b
    except ZeroDivisionError: return math.nan if a==0 or a!=a else math.copysign(math.inf,a)*math.copysign(1,b)
def fm(a,b):
    try: return a*b
    except OverflowError: return math.inf
OPS={}
def op(n):
    def d(f): OPS[n]=f; return f
    return d
UN={6:abs,7:lambda x:min(1.0,max(0.0,x)) if x==x else 0.0,22:lambda x:x-math.floor(x) if math.isfinite(x) else math.nan,24:lambda x:math.sqrt(x) if x>=0 else math.nan,25:lambda x:fdiv(1.0,math.sqrt(x)) if x>=0 else math.nan,26:lambda x:float(round(x)) if math.isfinite(x) else x,27:lambda x:float(math.floor(x)) if math.isfinite(x) else x,28:lambda x:float(math.ceil(x)) if math.isfinite(x) else x,29:lambda x:float(math.trunc(x)) if math.isfinite(x) else x,8:lambda x:x!=x,9:lambda x:math.isinf(x),10:lambda x:math.isfinite(x)}
UI={30:lambda x:int('{:032b}'.format(x)[::-1],2),31:lambda x:bin(x).count('1'),32:lambda x:(x&-x).bit_length()-1&M if x else M,33:lambda x:32-x.bit_length() if x else M}
def fmin(a,b): return b if a!=a else a if b!=b else min(a,b)
def fmax(a,b): return b if a!=a else a if b!=b else max(a,b)
BI={35:fmax,36:fmin,37:lambda a,b:max(sg(a),sg(b))&M,38:lambda a,b:min(sg(a),sg(b))&M,39:max,40:min}
def bfe(w,o,x,s):
    w&=31;o&=31; v=(x>>o)&((1<<w)-1); return (v-(1<<w))&M if s and w and v>>(w-1)&1 else v
TE={46:lambda a,b,c:fm(a,b)+c,48:lambda a,b,c:(a*b+c)&M,49:lambda a,b,c:(a*b+c)&M,51:lambda a,b,c:bfe(a,b,c,1),52:lambda a,b,c:bfe(a,b,c,0)}
class Prog:
    def __init__(s,path):
        t=dxasm.text(path); i=t.index('define void'); fn=t[i:t.index('\n}',i)]; s.n=int(re.search(r'!\{i32 (\d+), i32 1, i32 1\}',t[i:])[1]); s.B={}; cur='0'; s.B[cur]=[]; names={}
        s.lds=int(re.search(r'\[(\d+) x i32\] addrspace|addrspace\(3\) global \[(\d+)',t)[1] or 8192) if 'addrspace(3) global' in t else 0
        for l in fn.split('\n')[1:]:
            m=re.match(r'; <label>:(\S+)',l) or re.match(r'([\w.]+):',l)
            if m: cur=m[1]; s.B[cur]=[]; continue
            l=re.split(r'  ; ',l)[0].strip()
            if l: s.B[cur].append(l)
        s.B={b:c for b,c in s.B.items() if c}; s.first=next(iter(s.B))
        # words loaded as floats of which the program makes whole numbers are such
        T=[l for c in s.B.values() for l in c]; ex={m[1]:(m[2],int(m[3])) for m in (re.match(r'%(\S+) = extractvalue \S+ %(\S+), (\d+)',l) for l in T) if m}; s.whole={}
        for l in T:
            m=re.match(r'%\S+ = bitcast float %(\S+) to i32',l)
            if m and m[1] in ex: s.whole.setdefault(ex[m[1]][0],set()).add(ex[m[1]][1])
        s.R={b:s.compile(b) for b in s.B}
    def val(s,x):
        x=x.strip()
        if x.startswith('%'): return "v['%s']"%x[1:]
        if x in('true','false'): return str(x=='true')
        if x=='undef': return '0'
        if x.startswith('0x'): return repr(struct.unpack('>d',bytes.fromhex(x[2:].zfill(16)))[0]) if math.isfinite(struct.unpack('>d',bytes.fromhex(x[2:].zfill(16)))[0]) else "float('%r')"%struct.unpack('>d',bytes.fromhex(x[2:].zfill(16)))[0]
        if x=='zeroinitializer': return '0'
        if re.fullmatch(r'-?\d+',x): return str(int(x)&M)
        return repr(float(x))
    def compile(s,b):
        V=s.val; o=[]; ph=[]
        for l in s.B[b]:
            m=re.match(r'%([\w.]+) = (.*)',l); d="v['%s']"%m[1] if m else None; r=m[2] if m else l
            if r.startswith('phi'): ph.append((d,{p:V(x) for x,p in re.findall(r'\[ ([^,]+), %([\w.]+) \]',r)})); continue
            if ph is not None and ph: o.append('_n=('+','.join('{%s}[p]()'%','.join("'%s':lambda:%s"%(k,x) for k,x in e.items()) for _,e in ph)+',)'); o+=['%s=_n[%d]'%(q,i) for i,(q,_) in enumerate(ph)]; ph=[]
            m0=m[1] if m else None; a=re.match(r'(\w+)\s+(?:(?:nuw|nsw|exact|fast|arcp|inbounds)\s+)*(\S+)\s+(.*)',r); w=r.split()[0]
            two=lambda:[V(x) for x in a[3].split(',')]
            if w in('add','sub','mul'): x,y=two(); o.append('%s=(%s%s%s)&M'%(d,x,{'add':'+','sub':'-','mul':'*'}[w],y))
            elif w in('and','or','xor'): x,y=two(); o.append('%s=%s%s%s'%(d,x,{'and':'&','or':'|','xor':'^'}[w],y))
            elif w=='shl': x,y=two(); o.append('%s=(%s<<(%s&31))&M'%(d,x,y))
            elif w=='lshr': x,y=two(); o.append('%s=%s>>(%s&31)'%(d,x,y))
            elif w=='ashr': x,y=two(); o.append('%s=(sg(%s)>>(%s&31))&M'%(d,x,y))
            elif w=='udiv': x,y=two(); o.append('%s=%s//%s if %s else M'%(d,x,y,y))
            elif w=='urem': x,y=two(); o.append('%s=%s%%%s if %s else M'%(d,x,y,y))
            elif w=='fadd': x,y=two(); o.append('%s=%s+%s'%(d,x,y))
            elif w=='fsub': x,y=two(); o.append('%s=%s-%s'%(d,x,y))
            elif w=='fmul': x,y=two(); o.append('%s=fm(%s,%s)'%(d,x,y))
            elif w=='fdiv': x,y=two(); o.append('%s=fdiv(%s,%s)'%(d,x,y))
            elif w=='icmp':
                m=re.match(r'icmp (\w+) \S+ (.*)',r); x,y=[V(q) for q in m[2].split(',')]; k=m[1]; c={'eq':'==','ne':'!=','ugt':'>','uge':'>=','ult':'<','ule':'<=','sgt':'>','sge':'>=','slt':'<','sle':'<='}[k]; o.append('%s=sg(%s)%ssg(%s)'%(d,x,c,y) if k[0]=='s' else '%s=%s%s%s'%(d,x,c,y))
            elif w=='fcmp':
                m=re.match(r'fcmp (?:fast )?(\w+) \S+ (.*)',r); x,y=[V(q) for q in m[2].split(',')]; k=m[1]
                if k in('ord','uno'): o.append('%s=%s(%s==%s and %s==%s)'%(d,'' if k=='ord' else 'not ',x,x,y,y))
                else: c={'eq':'==','ne':'!=','gt':'>','ge':'>=','lt':'<','le':'<='}[k[1:]]; nan='(%s!=%s or %s!=%s)'%(x,x,y,y); o.append('%s=%s%s%s and not %s'%(d,x,c,y,nan) if k[0]=='o' else '%s=%s%s%s or %s'%(d,x,c,y,nan))
            elif w=='select': m=re.match(r'select i1 (\S+), \S+ (\S+), \S+ (\S+)$',r); o.append('%s=%s if %s else %s'%(d,V(m[2]),V(m[1]),V(m[3])))
            elif w=='bitcast': m=re.match(r'bitcast (\S+) (\S+) to (\S+)',r); o.append('%s=%s(%s)'%(d,'i2f' if m[3]=='float' else 'f2i',V(m[2])))
            elif w=='uitofp': m=re.match(r'uitofp \S+ (\S+) to',r); o.append('%s=float(%s)'%(d,V(m[1])))
            elif w=='sitofp': m=re.match(r'sitofp \S+ (\S+) to',r); o.append('%s=float(sg(%s))'%(d,V(m[1])))
            elif w in('fptoui','fptosi'): m=re.match(r'\w+ \S+ (\S+) to',r); o.append('%s=(int(%s)&M if math.isfinite(%s) else 0)'%(d,V(m[1]),V(m[1])))
            elif w in('zext','sext'): m=re.match(r'\w+ (\S+) (\S+) to',r); o.append('%s=%s(%s)'%(d,'int' if w=='zext' else 'M*int',V(m[2])))
            elif w=='trunc': m=re.match(r'trunc (\S+) (\S+) to i(\d+)',r); o.append('%s=%s&%d'%(d,V(m[2]),(1<<int(m[3]))-1))
            elif w=='getelementptr': m=re.search(r', i32 0, i32 (\S+)$',r); o.append('%s=%s'%(d,V(m[1])))
            elif w=='load': m=re.search(r'\* (\S+), align',r); o.append('%s=G.lds[%s]'%(d,V(m[1])))
            elif w=='store': m=re.match(r'store \S+ (\S+), \S+ addrspace\(3\)\* (\S+), align',r); o.append('G.lds[%s]=%s'%(V(m[2]),V(m[1])))
            elif w=='atomicrmw':
                m=re.match(r'atomicrmw (\w+) i32 addrspace\(3\)\* (\S+), i32 (\S+) ',r); x,y=V(m[2]),V(m[3]); o.append('%s=G.lds[%s]'%(d,x)); o.append('G.lds[%s]=%s'%(x,{'add':'(%s+%s)&M','or':'%s|%s','and':'%s&%s','umax':'max(%s,%s)','umin':'min(%s,%s)','max':'BI[37](%s,%s)','min':'BI[38](%s,%s)','xchg':'(%s,%s)[1]'}[m[1]]%(d,y)))
            elif w=='extractvalue': m=re.match(r'extractvalue \S+ (\S+), (\d+)',r); o.append('%s=%s[%s]'%(d,V(m[1]),m[2]))
            elif w=='ret': o.append('return None')
            elif w=='br':
                t=re.findall(r'label %([\w.]+)',r); m=re.match(r'br i1 (\S+),',r); o.append("return '%s' if %s else '%s'"%(t[0],V(m[1]),t[1]) if m else "return '%s'"%t[0])
            elif 'call' in r:
                m=re.match(r'call (\S+) @dx\.op\.([\w.]+)\((.*)\)$',r); A=[re.sub(r'^(%dx\.types\.Handle|%dx\.types\.ResourceProperties|%dx\.types\.ResBind|i\d+|float|half) ','',x.strip()) for x in re.split(r', (?![^{]*\})',m[3])]; k=int(A[0]); f=m[2]
                if k in UN: o.append('%s=UN[%d](%s)'%(d,k,V(A[1])))
                elif k in UI: o.append('%s=UI[%d](%s)'%(d,k,V(A[1])))
                elif k in BI: o.append('%s=BI[%d](%s,%s)'%(d,k,V(A[1]),V(A[2])))
                elif k in TE: o.append('%s=TE[%d](%s,%s,%s)'%(d,k,*map(V,A[1:4])))
                elif k in(95,96): o.append('%s=t'%d); s.flat=m0
                elif k==111: o.append('%s=t&63'%d)
                elif k==116: o.append('%s=[1<<(t&31) if t&32==0 else 0,1<<(t&31) if t&32 else 0,0,0]'%d)
                elif k==79: o.append('%s=G.cas(%s,%s,%s,%s) if G.mem else %s'%(d or '_q',V(A[1]),V(A[2]),V(A[5]),V(A[6]),V(A[5]))); o.append('if not G.mem: G.out.append(("X",0,%s))'%V(A[6]))
                elif k in(113,114): o.append('%s=%s'%(d,V(A[1])))
                elif k==110: o.append('%s=True'%d)
                elif k==69: o.append('G.store(%s,%s,[%s],True)'%(V(A[1]),V(A[2]),','.join('None' if x=='undef' else V(x) for x in A[4:8]))); o.append('G.out.append(("S",str(%s),%s))'%(V(A[1]),','.join(map(V,A[4:8]))))
                elif k==78: o.append('%s=G.atomic(%s,%s,%s,%s)'%(d or '_q',V(A[1]),A[2],V(A[3]),V(A[6])))
                elif k==94: o.append('%s=G.group[%s]'%(d,V(A[1])))
                elif k==217: o.append('%s=%r'%(d,A[1]))
                elif k==218: o.append('%s=("heap",%s)'%(d,V(A[1])))
                elif k==216: o.append('%s=(%s,%r)'%(d,V(A[1]),A[2]))
                elif k==59: o.append('%s=G.load(%s,("cb",%s),%r,%r)'%(d,V(A[1]),V(A[2]),f[-3:],sorted(s.whole.get(m0,()))))
                elif k==139: o.append('%s=G.load(%s,(%s,),%r,%r)'%(d,V(A[1]),V(A[2]),f[-3:],sorted(s.whole.get(m0,()))))
                elif k==68: o.append('%s=G.load(%s,("t",%s),%r,%r)'%(d,V(A[1]),V(A[2]),f[-3:],sorted(s.whole.get(m0,()))))
                elif k==140: o.append('G.store(%s,%s,[%s])'%(V(A[1]),V(A[2]),','.join('None' if x=='undef' else V(x) for x in A[4:8]))); o.append('G.out.append((str(%s),%s,%s))'%(V(A[1]),V(A[2]),','.join(map(V,A[4:8]))))
                elif k==118: o.append('%s=%s'%(d,'t&~63' if A[1]=='%'+str(getattr(s,'flat',None)) else V(A[1])))      # (each lane as if alone in its wave)
                elif k==80: o.append('BARRIER')
                else: raise SystemExit('operation %d: %s'%(k,r))
            else: raise SystemExit('not known: '+r)
        src='def f(v,p,t,G):\n'+''.join('    %s\n'%(x if x!='BARRIER' else 'yield') for x in o); src+='    yield\n' if 'yield' not in src else ''; g=dict(globals()); exec(src,g); return g['f'],'BARRIER' in o
SIZE=int(os.environ.get("SIZE",65536))
def key(h):
    a,p=h
    if a[0]=='heap': return ('H',a[1])
    l,u,sp,c=map(int,re.findall(r'i\d+ (-?\d+)',a)); return ('B',c,sp,l)
class Memory:
    def __init__(s,seed): s.w={}; s.kind={}; s.start={}; s.seed=seed
    def make(s,k,at,whole):
        x=int.from_bytes(hashlib.blake2b(repr((k,at,s.seed)).encode(),digest_size=8).digest(),'little')
        if whole and WIDE and MEM and os.environ.get("MIX"): return [x>>8&3,x>>8&15,700+(x>>8&1023),700+(x>>8&1023),M,1,0,4,8,x>>8&0xffc][x%10]   # (nobody, nothing and the kinds of index are numbers of their own)
        if whole: return ([x>>8&3,x>>8&15,1,(x>>8&7)+1] if not WIDE else [x>>8&3,x>>8&15,700+(x>>8&1023),700+(x>>8&1023)])[x&3]
        return f2i((x%4000001-2000000)/1e6)
    def word(s,h,at,whole):
        k=key(h); s.kind.setdefault(k,int(re.search(r'i32 (\d+)',h[1])[1]))
        if at&3 or at+4>SIZE: return 0
        if (k,at) not in s.w: s.w[k,at]=s.start[k,at]=s.make(k,at,whole)
        return s.w[k,at]
    def put(s,h,at,v):
        k=key(h); s.kind.setdefault(k,int(re.search(r'i32 (\d+)',h[1])[1]))
        if at+4<=SIZE: s.start.setdefault((k,at),0) if (k,at) not in s.w else None; s.w[k,at]=v&M
class Group:
    def __init__(s,n,seed): s.mem=Memory(seed) if MEM else None; s.lds=[0]*n; s.out=[]; s.seed=seed; s.group=(0 if WIDE or MEM else random.Random(seed).randrange(4),0,0); s.memo={}
    def cas(s,h,at,old,new):
        v=s.mem.word(h,at,True)
        if v==old: s.mem.put(h,at,new)
        s.out.append(("X",0,new)); return v
    def store(s,h,at,v,typed=False):
        if s.mem:
            for i,x in enumerate(v):
                if x is not None: s.mem.put(h,at*16+4*i if typed else at+4*i,f2i(x) if typed else x)
    def atomic(s,h,o,at,x):
        if s.mem: v=s.mem.word(h,at,True); s.mem.put(h,at,{0:(v+x)&M,1:v&x,2:v|x,3:v^x,4:BI[38](v,x),5:BI[37](v,x),6:min(v,x),7:max(v,x),8:x}[o]); return v
        k=('A',str(h),at); v=s.memo.get(k,0); s.memo[k]={0:(v+x)&M,1:v&x,2:v|x,3:v^x,4:BI[38](v,x),5:BI[37](v,x),6:min(v,x),7:max(v,x),8:x}[o]; return v
    def load(s,h,at,ty,whole,n=4):
        if s.mem:
            a=at[1]*16 if at[0] in('cb','t') else at[0]
            v=[s.mem.word(h,(a+4*i)&M,ty!='f32' or i in whole) for i in range(n)]; return [i2f(x) for x in v] if ty=='f32' else v
        return s.load0(h,at,ty,whole,n)
    def load0(s,h,at,ty,whole,n=4):
        def w(a,i):
            if ty=='f32' and i in whole: return i2f(w0(a,'i32'))
            return w0(a,ty)
        def w0(a,ty):
            k=(str(h),a,ty)
            if k not in s.memo:
                x=int.from_bytes(hashlib.blake2b(repr((k,s.seed)).encode(),digest_size=8).digest(),'little')
                s.memo[k]=(x%4000001-2000000)/1e6 if ty=='f32' else ([x>>8&3,x>>8&15,1,(x>>8&7)+1] if not WIDE else [x>>8&3,x>>8&15,700+(x>>8&1023),700+(x>>8&1023)])[x&3]
            return s.memo[k]
        # (each word by its own address, so that loads of other widths agree)
        return [w(at[:-1]+((at[-1]+4*i)&M,),i) if at[0]!='cb' and at[0]!='t' else w(at+(i,),i) for i in range(n)]
def run(p,seed,most=int(os.environ.get("MOST",3000000)),of=None):
    G=Group(p.lds,seed)
    if of: G.mem.w,G.mem.start,G.mem.make=dict(of.mem.start),dict(of.mem.start),lambda k,at,whole:G.new.append((k,at)) or 0; G.new=[]
    G.new=getattr(G,'new',[]); steps=[0]
    def thread(t):
        v={}; b,prev=p.first,None
        while b is not None:
            f,bar=p.R[b]; g=f(v,prev,t,G); steps[0]+=1
            if steps[0]>most: raise TimeoutError
            while True:
                try: next(g)
                except StopIteration as e: nb=e.value; break
                if bar: yield
            prev,b=b,nb
    T=[thread(t) for t in range(p.n)]
    while T: T=[x for x in T if next(x,1) is None]
    return G
if __name__=='__main__':
    A,B=Prog(sys.argv[1]),Prog(sys.argv[2]); print('threads',A.n,'and',B.n); same=hit=late=0
    for seed in range(int(sys.argv[4]) if len(sys.argv)>4 else 0,(int(sys.argv[4]) if len(sys.argv)>4 else 0)+int(sys.argv[3])):
        try: a=run(A,seed); b=run(B,seed,of=a if MEM else None)
        except TimeoutError: late+=1; continue
        loose=len(sys.argv)>5   # places come from a counter, in the order the threads get there: what is written is compared, not where
        if MEM:
            if b.new: print('seed',seed,'the other form reads',len(b.new),'words more',b.new[:2])
            hs=[k[1] for k in a.mem.kind if k[0]=='H']; ok=all(h<4096 for h in hs); n=sum(1 for (k,at),v in a.mem.w.items() if a.mem.start.get((k,at))!=v)
            U=lambda G:sorted((k,at,v) for (k,at),v in G.mem.w.items() if G.mem.start.get((k,at))!=v)
            if ok:
                f=open(MEM,'ab'); f.write(struct.pack('<4I',0x454E4353,seed,len(a.mem.kind),len(U(a))))
                for q,kind in a.mem.kind.items():
                    W=[(at,v) for (z,at),v in a.mem.start.items() if z==q]; f.write(struct.pack('<6I',0 if q[0]=='H' else 1,*(q[1:] if q[0]=='B' else (0,0,q[1])),kind,len(W))+b''.join(struct.pack('<2I',*x) for x in W))
                f.close()
            print('seed',seed,'heap entries',len(hs),'fits' if ok else 'OUTSIDE','words written',n)
        k=lambda G:sorted(repr(x[:1]+x[2:] if loose and x[0]!='S' else x) for x in G.out)+sorted(repr(x) for x in G.memo.items() if x[0][0]=='A'); full=a.lds!=[0]*len(a.lds); found=sum(1 for x in range(0,1024) if a.lds[6144+x]!=2139095039) if A.lds==8192 else 0
        if k(a)!=k(b) or (a.lds!=b.lds and not loose): print('seed',seed,'DIFFERENT',k(a)[:2],k(b)[:2],sum(x!=y for x,y in zip(a.lds,b.lds)),'words of the group')
        else: same+=1; hit+=(len(a.out)>4 if loose else found>0)
    print('the same',same,', of them with a hit',hit,', too long',late)
