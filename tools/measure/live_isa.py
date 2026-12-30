"""12/26: which vector registers are alive at each instruction of a compiled program (RDNA 2 disassembly), where the peak is, and what is only carried over it.
live_isa.py <file.bin> [n peaks]    (lane masks are ignored: a write under EXEC does not end the old value, so a value written in a branch keeps the old one alive: as the hardware's compiler must see it)"""
import sys,re,subprocess,collections
sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
def load(b):
    t=subprocess.run([regs.OD,'-d','--triple=amdgcn-amd-amdhsa','--mcpu=gfx1030',b],capture_output=True,text=True).stdout; I=[]
    for l in t.splitlines():
        m=re.match(r'\s+(\S+)\s*(.*?)\s*// ([0-9A-F]{12}):',l)
        if m: I.append((int(m[3],16),m[1],m[2],l))
    return I
STORE=re.compile(r'^(buffer_store|image_store|ds_write|ds_add|ds_or|ds_append|global_store|scratch_store|tbuffer_store|exp|v_cmp|v_readlane|v_readfirstlane|buffer_atomic|image_atomic|ds_(min|max|and|xor|inc)|global_atomic)')
def vr(x):
    o=set()
    for m in re.finditer(r'\bv(\d+)\b|\bv\[(\d+):(\d+)\]',x): o|={int(m[1])} if m[1] else set(range(int(m[2]),int(m[3])+1))
    return o
def rw(op,a):
    p=[]; d=0; c=''
    for ch in a:
        if ch in '[(': d+=1
        if ch in '])': d-=1
        if ch==',' and d==0: p.append(c); c=''
        else: c+=ch
    p.append(c); 
    if STORE.match(op):
        r=set().union(*[vr(x) for x in p]); w=set()
        if ('atomic' in op and ' glc' in a) or '_rtn' in op: w=vr(p[0])
        return r,w
    w=vr(p[0]); r=set().union(*[vr(x) for x in p[1:]]) if len(p)>1 else set()
    if op.startswith(('v_fmac','v_mac','v_writelane','v_swap')): r|=w
    if op.startswith('v_swap'): w|=vr(p[1])
    if re.search(r'd16|_hi16|op_sel|dst_sel:(WORD|BYTE)',op+a): r|=w
    return r,w
def analyse(I):
    at={x[0]:i for i,x in enumerate(I)}; n=len(I); suc=[[] for _ in range(n)]
    for i,(ad,op,a,l) in enumerate(I):
        if op=='s_endpgm': continue
        if op.startswith(('s_branch','s_cbranch')):
            m=re.search(r'(-?\d+)',a); k=int(m[1]); k=k-65536 if k>32767 else k; t=at.get(ad+4+4*k)
            if t is None:
                print('no target',l); continue
            suc[i].append(t)
            if op=='s_branch': continue
        if i+1<n: suc[i].append(i+1)
    R=[rw(x[1],x[2]) for x in I]
    # a write counts as an end of the old value only where the exec mask is as at the last read's place: taken plainly (all writes end it)
    live=[0]*n; ch=True; use=[sum(1<<v for v in r) for r,_ in R]; de=[sum(1<<v for v in w) for _,w in R]; rounds=0
    while ch and rounds<60:
        ch=False; rounds+=1
        for i in range(n-1,-1,-1):
            o=0
            for s in suc[i]: o|=live[s]
            v=use[i]|(o&~de[i])
            if v!=live[i]: live[i]=v; ch=True
    return R,suc,live
if __name__=='__main__':
    I=load(sys.argv[1]); R,suc,live=analyse(I); c=[bin(x).count('1') for x in live]; top=max(c); print('instructions',len(I),'most alive',top)
    H=collections.Counter(min(9,x*10//max(top,1)) for x in c); print('instructions by share of the peak:',[H[i] for i in range(10)])
    loops=[(suc[i][0],i) for i in range(len(I)) if I[i][1].startswith(('s_branch','s_cbranch')) and suc[i] and suc[i][0]<=i]
    seen=[]; N=int(sys.argv[2]) if len(sys.argv)>2 else 4
    for i in sorted(range(len(I)),key=lambda i:-c[i]):
        if any(abs(i-j)<150 for j in seen): continue
        seen.append(i); 
        if len(seen)>N: break
        vs=[v for v in range(256) if live[i]>>v&1]; nx=[]
        for v in vs:
            d=next((k-i for k in range(i,min(len(I),i+20000)) if v in R[k][0]),None); p=next((i-k for k in range(i-1,-1,-1) if v in R[k][1]),None); nx.append((d if d is not None else 99999,p if p is not None else 99999,v))
        far=[x for x in nx if x[0]>200]; inl=[(a,b) for a,b in loops if a<=i<=b]
        print(f'\n#{i} at {I[i][0]:x}: {c[i]} alive, in {len(inl)} loops {inl[-3:]}; next read more than 200 instructions on: {len(far)}, 1000: {sum(x[0]>1000 for x in nx)}; written more than 1000 before: {sum(x[1]>1000 for x in nx)}')
        print('  ',I[i][3].split('//')[0].strip()[:120]); print('   carried furthest:',[f'v{v} +{d}' for d,_,v in sorted(far,reverse=True)[:14]])
