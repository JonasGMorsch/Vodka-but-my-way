"""12/27: which entries of its tables each pixel program reads through a table's word (t252, space 1), from its code. For joined draws: a table written anew changes nothing for a
program that reads none of what is new in it. usage: ps_reads.py <pack> <out.reads> [hash…]
file: 'READS1\\0\\0', count, 0; each: hash u64, n u32 (0xffffffff: anything), 0; then n words slot<<24|entry"""
import sys,os,re,struct,subprocess,tempfile,concurrent.futures as F
sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs,why_split
DX='C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/dxc.exe'; T='@WORK@/victory-cache/rga/join/tmp'; PACK=sys.argv[1]
def read(t,words):
    """slot -> entries; None: cannot be told"""
    h=set(); cb=set(); R={}; V={}     # V: register -> (word of b0 | None, shift right, shift left, plus)   value = ((w>>r)<<l)+plus
    use={}; out={}
    def val(x):
        if x in V: return V[x]
        if re.fullmatch(r'-?\d+',x): return (None,0,0,int(x))
        return ('?',)
    for l in t.split('\n'):
        m=re.match(r'\s+(%[\w.]+) = (.*)',l)
        if not m:
            continue
        d,b=m[1],m[2]
        if 'createHandleFromBinding' in b:
            q=re.search(r'ResBind \{ i32 (\d+), i32 (\d+), i32 (\d+), i8 (\d) \}',b)
            if q and q[1]=='252' and q[3]=='1' and q[4]=='0': h.add(d)
            elif ('zeroinitializer' in b or q and (q[1],q[3],q[4])==('0','0','2')): cb.add(d)
        elif 'annotateHandle' in b:
            s=re.search(r'Handle (%[\w.]+)',b)[1]
            if s in h: h.add(d)
            if s in cb: cb.add(d)
        elif 'cbufferLoadLegacy.i32' in b:
            s=re.search(r'Handle (%[\w.]+), i32 (\S+)\)',b)
            if s and s[1] in cb:
                if not s[2].isdigit(): return None
                R[d]=int(s[2])*4
        elif b.startswith('extractvalue %dx.types.CBufRet.i32'):
            s=re.search(r'CBufRet.i32 (%[\w.]+), (\d)',b)
            if s and s[1] in R: V[d]=(R[s[1]]+int(s[2]),0,0,0)
        elif re.match(r'(lshr|shl|and|or|add)\b',b):
            s=re.match(r'(\w+)(?: \w+)* i32 (\S+), (\S+)',b.split('  ;')[0])
            if s:
                o,x,y=s[1],val(s[2]),val(s[3]); 
                if x[0] is None and y[0] not in(None,'?'): x,y=y,x
                if x[0] not in (None,'?') and y[0] is None:
                    k=y[3]
                    if o=='lshr' and x[2]==0 and x[3]==0: V[d]=(x[0],x[1]+k,0,0)
                    elif o=='shl' : V[d]=(x[0],x[1],x[2]+k,x[3]<<k)
                    elif o in('add','or') and (o=='add' or 0<=k<(1<<x[2])): V[d]=(x[0],x[1],x[2],x[3]+k)
                    elif o=='and' and (k&0xffffffff)==((0xffffffff<<(x[1]))&0xffffffff) : V[d]=x
                    elif o=='and' and k in(-8&0xffffffff,-8,0x1ffffffc,0x7fffffc) and (x[1],x[2],x[3])==(3,0,0): V[d]=(x[0],5,2,0)
        if ('ufferLoad' in b) and re.search(r'Handle (%[\w.]+), i32 (\S+?),',b):
            s=re.search(r'Handle (%[\w.]+), i32 (\S+?),',b)
            if s[1] in h:
                a=val(s[2]); 
                if a[0] in(None,'?') or a[1:3]!=(5,2) or a[3]<0 or a[3]%4: return None
                k=re.search(r'i8 (\d+)',b); mask=int(k[1]) if k else 15
                if a[0] not in words: return None
                for i in range(4):
                    if mask>>i&1: out.setdefault(words[a[0]],set()).add(a[3]//4+i)
    # any other use of the handle or of a table's word
    for l in t.split('\n'):
        if any(re.search(re.escape(x)+r'(?![\w.])',l) for x in h) and 'ufferLoad' not in l and 'Handle' not in l.split('=')[-1][:60]: return None
    return out
def one(k):
    f,r=ALL; c=regs.code(open(PACK,'rb'),r[k]); p='%s/r%016x'%(T,k[0]); open(p,'wb').write(c)
    t=subprocess.run([DX,'-dumpbin',p.replace('/','\\')],capture_output=True,text=True,errors='replace',creationflags=0x40).stdout; os.remove(p)
    b=why_split.bind(k[0],2); w={n:s for n,s,src,_ in why_split.parse(b)['words'] if src==2}
    o=read(t,w); return k[0],o,w
if __name__=='__main__':
    os.makedirs(T,exist_ok=True); ALL=regs.rows(PACK); why_split.f,why_split.rows=ALL; import threading; lock=threading.Lock(); raw=open(PACK,'rb')
    def bind(h,st):
        e=ALL[1].get((h,st,0))
        with lock: raw.seek(e[0]); return raw.read(e[1] if False else e[2])
    why_split.bind=bind
    want=[int(x,16) for x in sys.argv[3:]]; K=[k for k in ALL[1] if k[1]==2 and k[2]==0 and (not want or k[0] in want)]
    n=bad=0; body=[]
    with F.ThreadPoolExecutor(int(os.environ.get('N','34'))) as ex:
        for h,o,w in ex.map(one,K):
            n+=1; bad+=o is None
            e=None if o is None else sorted(s<<24|x for s,v in o.items() for x in v)
            if want: print('%016x'%h,w,o)
            body.append(struct.pack('<QII',h,0xffffffff if e is None else len(e),0)+(b'' if e is None else struct.pack('<%dI'%len(e),*e)))
    open(sys.argv[2],'wb').write(b'READS1\0\0'+struct.pack('<II',n,0)+b''.join(body)); print(n,'pixel programs,',bad,'whose reads cannot be told')
