"""12/29: FSR's programs with what never changes worked out beforehand: the slice (they run with one), and the weights they fetch (a table that is the same for good).
The same integers come out. usage: fsr_bake.py <out folder> [hash ...]   in: fsr/own/<hash>.dxil, fsr/own/read-1.bin"""
import sys,os,re,struct,glob,collections,concurrent.futures as cf
sys.path.insert(0,'@WORK@/victory-cache/scripts'); import dxopt,dxasm as A
OWN='@WORK@/victory-cache/fsr/own/'; W=open(OWN+'read-1.bin','rb').read()
FIRST=['-simplifycfg','-instcombine','-loop-simplify','-lcssa','-loop-rotate,MaxHeaderSize=100000','-instcombine','-loop-simplify','-lcssa','-indvars']
UN=['-loop-simplify','-lcssa','-loop-unroll,Threshold=1000000,pragma-unroll-threshold=1000000','-simplifycfg','-sroa','-instcombine','-gvn','-dse','-adce','-simplifycfg']
FIN=['-instcombine','-reassociate','-gvn','-instcombine','-adce','-simplifycfg']
def opt(t,ps):
    b=A.assemble(t); return dxopt.run(b,ps+['-S'])[1]
def mark(t):
    """Tells the compiler to unroll every loop: a jump back gets the mark it looks for."""
    seen={'%0'}; out=[]; n=0
    for l in t.split('\n'):
        m=re.match(r'; <label>:(\d+)',l)
        if m: seen.add('%'+m.group(1))
        if re.match(r'\s+br ',l) and '!llvm.loop' not in l and any(x in seen for x in re.findall(r'label (%\d+)',l)): l+=', !llvm.loop !%d'%(90000+2*n); n+=1
        out.append(l)
    return '\n'.join(out)+''.join('\n!%d = distinct !{!%d, !%d}\n!%d = !{!"llvm.loop.unroll.full"}'%(90000+2*i,90000+2*i,90001+2*i,90001+2*i) for i in range(n))+'\n',n
def fold(t):
    """Loads of the table at places that are known: what is there."""
    h=[m for m in re.findall(r'(%\d+) = call %dx\.types\.Handle @dx\.op\.createHandle\(i32 57, i8 0, i32 \d+, i32 21, i1 false\)',t)]
    if not h: return t,0,0
    # (a * b + c with a and b known: the compiler does not know its own operation)
    t=re.sub(r'call i32 @dx\.op\.tertiary\.i32\(i32 4[89], i32 (-?\d+), i32 (-?\d+), i32 ([^)]+)\)',lambda m:'add i32 %s, %d'%(m.group(3),(int(m.group(1))*int(m.group(2))+2**31)%2**32-2**31),t)
    known={}; left=0
    for v,hh,at in re.findall(r'(%\S+) = call %dx\.types\.ResRet\.i32 @dx\.op\.rawBufferLoad\.i32\(i32 139, %dx\.types\.Handle (%\d+), i32 ([^,]+),',t):
        if hh not in h: continue
        if re.fullmatch(r'-?\d+',at): known[v]=int(at)
        else: left+=1
    def ex(m):
        v,i=m.group(2),int(m.group(3))
        if v not in known: return m.group(0)
        return '%s = add i32 0, %d'%(m.group(1),struct.unpack_from('<i',W,known[v]+4*i)[0])
    t=re.sub(r'(%\S+) = extractvalue %dx\.types\.ResRet\.i32 (%\S+), (\d)',ex,t)
    return t,len(known),left
def bake(h):
    b=open(OWN+h+'.dxil','rb').read(); t=dxopt.run(b,['-S'])[1]
    t=re.sub(r'call i32 @dx\.op\.(threadId|groupId)\.i32\(i32 9[34], i32 2\)','add i32 0, 0',t)
    t=t.replace('llvm.loop.unroll.disable','llvm.loop.unroll.full'); said=[]
    for turn in range(8):
        t=opt(t,FIRST); t,loops=mark(t); t=opt(t,UN); t,n,left=fold(t); said.append((loops,n,left))
        if n==0 and loops==0 and turn: break
    t=opt(t,FIN)
    for f in set(re.findall(r'^declare .*@([\w.]+)\(',t,re.M)):
        if len(re.findall(re.escape('@'+f+'('),t))==1: t=re.sub(r'^declare .*@'+re.escape(f)+r'\(.*\n','',t,flags=re.M)
    return t,said
def count(t): return {k:len(re.findall(p,t)) for k,p in dict(loads=r'= call .*rawBufferLoad',dots='= call .*dot4Add',alloca=' = alloca ',labels=r'; <label>',lines='\n').items()}
if __name__=='__main__':
    O=sys.argv[1]; os.makedirs(O,exist_ok=True)
    def one(h):
        try:
            t,s=bake(h); open('%s/%s.ll'%(O,h),'w').write(t); open('%s/%s.dxil'%(O,h),'wb').write(A.sign(A.assemble(t))); return h,s,count(t)
        except BaseException as e: return h,'FAILED',repr(e)[:900]
    for h in sys.argv[2:]: print(*one(h),flush=True)
