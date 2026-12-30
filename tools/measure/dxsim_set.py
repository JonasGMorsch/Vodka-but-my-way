"""12/26: dxsim with some constants given, so that a program goes past its first tests (with made-up ones it often leaves at once and 'the same' proves nothing).
py -3.11 dxsim_set.py A.ll B.ll --set=128.1:f1920,f1088,f0.000520833,f0.00091911 --set=129.157:0,0,0,0 [--seeds=N --groups=N]    (register.row of space1: values, f = float)
Says how many runs wrote anything, and how many blocks of A were reached."""
import sys,struct; sys.path.insert(0,'@WORK@/pgo'); import dxsim as d,numpy as np
S=[a[6:] for a in sys.argv if a.startswith('--set=')]; sys.argv=[a for a in sys.argv if not a.startswith('--set=')]; P={}
for s in S:
    k,v=s.split(':'); reg,row=map(int,k.split('.'))
    for c,x in enumerate(v.split(',')):
        w=struct.unpack('<I',struct.pack('<f',float(x[1:])))[0] if x[0]=='f' else int(x,0)&0xffffffff
        for lo in(reg,2*reg): P[((2<<56)^(1<<40)^lo,row*16+4*c)]=w
o=d.Memory.__init__
def init(self,seed): o(self,seed); self.overlay=dict(P)
d.Memory.__init__=init
args=[a for a in sys.argv[1:] if not a.startswith('--')]; opt=dict(a[2:].split('=',1) for a in sys.argv[1:] if a.startswith('--')); seeds,groups=int(opt.get('seeds',8)),int(opt.get('groups',2)); cap=int(opt.get('cap',3000000))
ms=[d.Machine(p) for p in args]; same=diff=stop=wrote=0; far=set()
def close(a,b):
    if a==b: return True
    x,y=(struct.unpack('<f',struct.pack('<I',v&0xffffffff))[0] for v in(a,b)); return x!=x and y!=y or abs(x-y)<=1e-4*max(abs(x),abs(y),1e-3)
exact=near=0
for seed in range(1,seeds+1):
    for g in range(groups):
        gr=(3+g*5,2+g*3,0); out=[]
        for m in ms:
            try: mem,st=m.run(seed,gr,cap); out.append((mem.log,st))
            except d.Stop as e: out.append(('stop',str(e)))
        if any(x[0]=='stop' for x in out): stop+=1; print('stopped',seed,[x[1] for x in out]); continue
        a,b=({(w,k):v for w,k,v in x[0]} for x in out); wrote+=bool(a); far.add(out[0][1])
        if a==b: exact+=1
        elif a.keys()==b.keys() and all(close(a[k],b[k]) for k in a): near+=1
        else:
            diff+=1; bad=[k for k in set(a)|set(b) if a.get(k)!=b.get(k)]; print('seed',seed,gr,'differs at',len(bad),'of',len(a),[(k[0],hex(a.get(k,0)),hex(b.get(k,0))) for k in bad[:3]])
print(f'exact {exact}, equal within 1e-4 {near}, different {diff}, stopped {stop}; {wrote} runs wrote; steps {min(far,default=0)} to {max(far,default=0)}')

print('wave bit operations run, with several lanes\' bits, most different values:',d.WAVE_BITS)

# which of B's blocks with a picked row (four or more numbers picked one after another) were run, and how many blocks at all
import re
if len(args)>1:
    t=open(args[1]).read(); i=t.index('define void @main'); T=t[i:t.index('\n}\n',i)]; seen=getattr(ms[1],'seen',{}); cur='%0'; bl={}
    for l in T.split('\n')[1:]:
        m=re.match(r'; <label>:(\d+)',l) or re.match(r'([\w.]+):',l)
        if m: cur='%'+m[1]
        bl.setdefault(cur,[]).append(l)
    rows=[b for b,x in bl.items() if sum(bool(re.search(r'= select i1 %[\w.]+, i32 \d{2,}, i32 ',l)) for l in x)>=4]
    print('blocks of B run:',len(seen),'of',len(bl),'; with a picked row:',{b:seen.get(b,0) for b in rows})
