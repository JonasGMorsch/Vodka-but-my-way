"""Who makes or frees graphics memory, from switches and samples (12/25). A call is seen only if it slept or was sampled.
usage: mem_makers.py <pack> [<from s> <to s>]"""
import sys,pickle,re,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); A,B=(float(sys.argv[2])*1e6,float(sys.argv[3])*1e6) if len(sys.argv)>3 else (0,1<<60); F,N,st=D['F'],D['names'],D['st']
KIND=[('heap',re.compile(r'CDevice::CreateHeap')),('committed',re.compile(r'CDevice::CreateCommittedResource')),('placed',re.compile(r'CDevice::CreatePlacedResource')),('free',re.compile(r'DeallocateCB|VidMmCloseAllocation')),('list/allocator',re.compile(r'CreateCommandList|CreateCommandAllocator')),('resident',re.compile(r'EnqueueMakeResident|CDevice::MakeResident'))]
kind={i:k for k,r in reversed(KIND) for i,f in enumerate(F) if r.search(f)}
def s(f):
    p=None
    while p!=f: p=f; f=re.sub(r'<[^<>]*>','',f)
    return f.split('!')[-1].replace('larp_gpu::','')
skip=re.compile(r'windows|closure|Win32|^core::|^std::|^alloc::|^\?|^place$')
off={}; C=Co.defaultdict(lambda:[0,0,0,0,set()])
def key(v,tid):
    k=[kind[i] for i in v if i in kind]
    if not k: return None
    k=next(x for x,_ in KIND if x in k)
    o=[s(F[i]) for i in v if F[i].startswith('larp-134')]; o=[x for x in o if x and not skip.search(x)]
    return k,re.sub(r'[- ]\d+$','',N.get(tid) or 'game')or'game',' < '.join(o[:4])
for t,new,old,cpu,why in D['cs']:
    if old in N: off[old]=t
    if new in off:
        a=off.pop(new)
        if t<A or a>B: continue
        k=key(st.get((t,new),()),new)
        if k: e=C[k]; d=(t-a)/1e3; e[0]+=d; e[1]+=1; e[2]=max(e[2],d); e[4].add(t//20000)
for q in D['sm']:
    if A<=q[0]<=B:
        k=key(st.get(tuple(q[:2]),()),q[1])
        if k: C[k][3]+=1; C[k][4].add(q[0]//20000)
print('waited ms | sleeps | longest | samples | in how many 20 ms slices')
for k,e in sorted(C.items(),key=lambda x:-(x[1][0]+x[1][3]))[:26]: print('%7.0f %5d %6.1f %5d %5d  %-14s %-20s %s'%(e[0],e[1],e[2],e[3],len(e[4]),k[0],k[1].replace('Unknown','game')[:20],k[2][:230]))
