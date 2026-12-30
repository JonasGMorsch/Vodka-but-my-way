"""12/29: the processor's ms a frame out of a trace of the loop (work/logs/*.trace): by own code, by job (innermost named function of ours), by thread, and how many threads work at once.
usage: trace_jobs.py <trace> <frames> [rows]"""
import gzip,struct,sys,re,collections as C
b=gzip.open(sys.argv[1]).read(); F=float(sys.argv[2]); top=int(sys.argv[3]) if len(sys.argv)>3 else 40; p=0
def u(f):
    global p; v=struct.unpack_from('<'+f,b,p); p+=struct.calcsize('<'+f); return v
def s():
    global p; n=k=0
    while 1:
        c=b[p]; p+=1; n|=(c&127)<<k; k+=7
        if c<128: break
    p+=n; return b[p-n:p].decode('utf8','replace')
_,a,z,hz=u('iqqd'); names={}
for _ in range(u('i')[0]): k=u('i')[0]; names[k]=s()
W=[s() for _ in range(u('i')[0])]; P=[]
for _ in range(u('i')[0]): n=u('i')[0]; P.append(u('%di'%n))
S=[];R=[]
for _ in range(u('i')[0]):
    T,k,A,B=u('qBii'); path=u('i')[0] if k!=1 else -1
    (S if k==2 else R).append((T,k,A,B,path))
S=[x for x in S if a<=x[0]<=z]; R.sort(); ms=1000/hz
# real time on a processor, by thread
on={};run=C.Counter();ev=[]
for T,k,A,B,path in R:
    if k: continue
    B&=0x7fffffff
    if B in on: t=on.pop(B); q0,q1=max(t,a),min(T,z); 
    else: q0=q1=0
    if q1>q0: run[B]+=(q1-q0)*ms; ev+=[(q0,1),(q1,-1)]
    if A in names: on[A]=T
tot=sum(run.values())/F; w=tot/len(S) # ms a frame a sample stands for
print('%.1f s, %d frames: %.1f ms of processor a frame in %d threads, %d samples'%((z-a)/hz,F,tot,len(run),len(S)))
def sh(f):
    q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return f or q
W=[sh(x) for x in W]
own=C.Counter();mod=C.Counter();job=C.Counter();jobt=C.defaultdict(C.Counter)
GAME="the game's own code"
def m(f):
    if f.startswith('the game'): return GAME
    if '.dll' in f or 'kernel' in f.lower(): return f.split(':')[0]
    return 'runner: '+'::'.join(f.split('::')[:3])
DULL=re.compile(r'^(std|core|alloc)::|\.dll|kernel|__scrt|closure_env|FnOnce|^\(')
for T,k,A,B,path in S:
    f=W[B] if 0<=B<len(W) else '?'; own[f]+=w; mod[m(f)]+=w
    pp=[W[k] for k in P[path]] if 0<=path<len(P) else []
    j=next((x for x in [f,*pp] if not DULL.search(x)),'(no path)'); job[j]+=w; jobt[j][names.get(A) or 'no name']+=w
for t,c in (('by whose code it is',mod),('own time',own),('innermost named function',job)):
    print('\n'+t); 
    for k,v in c.most_common(top): print('%7.2f  %s'%(v,k[:130]))
print('\nby thread name'); g=C.Counter(); 
for k,v in run.items(): g[re.sub(r'\d+','#',names.get(k) or 'no name')]+=v/F
for k,v in g.most_common(25): print('%7.2f  %s'%(v,k))
ev.sort(); n=0; last=a; H=C.Counter()
for t,d in ev: H[n]+=(t-last)*ms/F; last=t; n+=d
print('\nthreads at work at once, ms a frame: '+', '.join('%s %.1f'%(l,sum(v for k,v in H.items() if lo<=k<=hi)) for l,lo,hi in (('0-2',0,2),('3-5',3,5),('6-10',6,10),('11-17',11,17),('18-25',18,25),('26+',26,99))))
if len(sys.argv)>4: # what stands behind one piece of code: the first named function of ours or the thread
    print('\nbehind '+sys.argv[4]); g=C.Counter(); u2=C.Counter()
    for T,k,A,B,path in S:
        if sys.argv[4] not in W[B]: continue
        pp=[W[k] for k in P[path]] if 0<=path<len(P) else []; g[' < '.join([x for x in pp if x!=W[B]][:4]) or '(no path) '+re.sub(r'\d+','#',names.get(A) or 'no name')]+=w
    for k,v in g.most_common(24): print('%7.2f  %s'%(v,k[:230]))
