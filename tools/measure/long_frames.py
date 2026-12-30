"""What long frames spend their time on that normal ones do not (12/25). The chain of work behind each frame's present is walked back
(as critical_path.py), charged to its frame, and the long frames' mean is compared with that of the normal ones beside them.
usage: py -3.11 -I long_frames.py <title image> <long over ms> <pack> [<pack> ...]"""
import sys,pickle,bisect,collections as Co,re,struct
IMG,LONG=sys.argv[1],float(sys.argv[2])*1e3
d=open(IMG,'rb').read(); pe=struct.unpack_from('<I',d,60)[0]; ns=struct.unpack_from('<H',d,pe+6)[0]; so=struct.unpack_from('<H',d,pe+20)[0]
pr,ps=struct.unpack_from('<II',d,pe+24+112+24); sec=[struct.unpack_from('<8sIIII',d,pe+24+so+40*i) for i in range(ns)]
off=lambda r: next((r-q[2]+q[4] for q in sec if q[2]<=r<q[2]+max(q[1],q[3])),None)
o=off(pr); Rf=sorted(x for x in struct.iter_unpack('<III',d[o:o+ps//12*12]) if x[0]); S0=[x[0] for x in Rf]; memo={}
size=max(q[2]+q[1] for q in sec)
def root(a):
    if a in memo: return memo[a]
    i=bisect.bisect_right(S0,a)-1; g=Rf[i] if i>=0 and a<Rf[i][1] else None; r=a&~0xff
    if g:
        for _ in range(8):
            u=off(g[2])
            if u is None or not d[u]>>3&4: break
            g=struct.unpack_from('<III',d,u+4+2*((d[u+2]+1)&~1))
        r=g[0]
    memo[a]=r; return r
SYS=('ntoskrnl','ntdll','KernelBase','KERNELBASE','kernel32','win32u','hal','dxgkrnl','dxgmms2')
def walk(path):
    D=pickle.load(open(path,'rb')); F,N,st=D['F'],D['names'],D['st']
    # The image's base: worker_look is called from title+0x221c25c.
    base=None
    for v in st.values():
        for a,b in zip(v,v[1:]):
            if 'job_wait::worker_look' in F[a] and '!0x' in F[b]: base=int(F[b].split('!')[1],16)-0x221c261; break
        if base: break
    base=base or 0x7fffc6300000
    nm=[]
    for f in F:
        m=re.search(r'!0x([0-9a-f]+)$',f)
        if m and base<=int(m[1],16)<base+size: nm.append('T:%x'%root(int(m[1],16)-base))
        else:
            f=f.replace('larp-134-v6.exe!',''); p=None
            while p!=f: p=f; f=re.sub(r'<[^<>]*>','',f)
            nm.append(f[-70:])
    run=Co.defaultdict(list); on={}
    for t,new,old,cpu,why in D['cs']:
        if old in on: run[old].append((on.pop(old),t))
        if new in N: on[new]=t
    starts={t:[a for a,b in v] for t,v in run.items()}
    rd=Co.defaultdict(list)
    for t,who,whom,ours in D['rd']: rd[whom].append((t,who if ours and who in N else 0))
    rt={k:[x[0] for x in v] for k,v in rd.items()}
    smp=Co.defaultdict(list)
    for t,tid in D['sm']: smp[tid].append(t)
    # Frame ends: the exe's own log of every frame over 32 ms, put on the trace's clock by the present calls seen in it.
    pres={i for i,f in enumerate(F) if 'larp_gpu::host::Host::present' in f}; P=Co.defaultdict(list)
    for (t,tid),v in st.items():
        if pres.intersection(v): P[tid].append(t)
    main=max(P,key=lambda k:len(P[k])); p=sorted(P[main])
    import glob,datetime as dt
    lab=re.search(r'([^/\\]+)\.pkl',path)[1]; B='@WORK@/GTA6/PrivateBuildV6/'
    line=[l for l in open(B+'logs/ab-interleave.txt','rb').read().replace(b'\0',b'').decode('utf-8','replace').split('\n') if l.startswith(lab+' ')][-1]
    log=open(glob.glob(B+'benchmarks/'+re.search(r'run=(\S+)',line)[1]+'/victory.log')[0],encoding='utf-8',errors='replace').read().split('\n')
    t0=dt.datetime.fromisoformat(open('@WORK@/victory-cache/xperf/%s.txt'%lab).read().split('\n')[0].split()[1])+dt.timedelta(hours=3)
    Z=[((dt.datetime.fromisoformat(l[:26])-t0).total_seconds()*1e6,float(re.search(r'dt_ms=([\d.]+)',l)[1])*1e3,l) for l in log if 'hitch: frame interval' in l and 'dt_ms=' in l]
    end=max(c[0] for c in D['cs'])
    def score(o,w):
        n=k=0
        for z,_,_ in Z:
            x=z-o
            if 0<x<end:
                k+=1; i=bisect.bisect_left(p,x); n+=min(abs(p[j]-x) for j in(i-1,i) if 0<=j<len(p))<w
        return n/max(k,40)
    best=max(range(-1000000,6000000,300),key=lambda o:score(o,500)); best=max(range(best-600,best+600,50),key=lambda o:score(o,250))
    print(lab,'log to trace %.3f s, %.0f%% of its frame ends at a present (chance: %.0f%%)'%(best/1e6,100*score(best,500),100*sorted(score(o,500) for o in range(-1000000,6000000,70000))[50]))
    marks=[(z-best-d_,z-best,l) for z,d_,l in Z if z-best-d_>0 and z-best<end]
    out=[]
    for a,b,l in marks:
        inc,wait,thr=Co.Counter(),Co.Counter(),Co.Counter(); t,tid,guard=b,main,0; seen=set()
        grp=lambda q: re.sub(r'[\s_#:-]*\d+$','',N.get(q,'?')) if N.get(q,'?') not in('?','Unknown','') else 'game main' if q==main else 'game'
        while t>a and guard<100000:
            guard+=1; v=run.get(tid); i=bisect.bisect_right(starts.get(tid,[]),t-1)-1 if v else -1
            if i<0: wait['lost']+=t-a; break
            x,y=v[i]; x0=max(x,a)
            if y<t:      # asleep at t: who wakes it after
                n=v[i+1][0] if i+1<len(v) else 0; r=rt.get(tid,[]); q=bisect.bisect_right(r,n)-1; who=rd[tid][q][1] if n and q>=0 and r[q]>=y else 0
                if who and who!=tid and (tid,t) not in seen: seen.add((tid,t)); tid=who; continue
                u=[nm[z] for z in st.get((n,tid),()) if not F[z].startswith(SYS)][:2]
                wait['asleep, not woken by ours | %s | %s'%(grp(tid),' < '.join(u))]+=t-max(y,a); t=max(y,a); continue
            s=smp[tid]; j=bisect.bisect_left(s,x0); k=bisect.bisect_right(s,t); keys=s[j:k] or [x]
            for z in keys:
                u={nm[q] for q in st.get((z,tid),()) if not F[q].startswith(SYS)}; w=(t-x0)/len(keys)
                for q in u: inc[q]+=w
                sysf=[F[q] for q in st.get((z,tid),())][:1]
                if sysf and sysf[0].startswith('ntoskrnl') and s[j:k]: inc['[kernel] '+sysf[0].split('!')[-1]]+=w; inc['[kernel, all]']+=w
            thr[grp(tid)]+=t-x0; t=x0
            if t<=a: break
            r=rt.get(tid,[]); q=bisect.bisect_right(r,x)-1; prev=max(v[i-1][1] if i else a,a)
            if q>=0 and r[q]>=prev:
                z,who=rd[tid][q]; wait['ready, no core yet']+=t-z; t=z
                if who and who!=tid: tid=who; continue
                u=[nm[q] for q in st.get((x,tid),()) if not F[q].startswith(SYS)][:2]
                wait['disk/GPU/timer | %s | %s'%(grp(tid),' < '.join(u))]+=t-prev; t=prev
            else: wait['pushed off its core | '+grp(tid)]+=t-prev; t=prev
        out.append((a,b-a,inc,wait,thr,l))
    return out
LO,NO=[],[]
for p in sys.argv[3:]:
    fr=walk(p); lo=[f for f in fr if f[1]>LONG]; no=[f for f in fr if f[1]<36000]
    print(p.split('/')[-1],len(fr),'frames over 32 ms, long:',[(round(f[0]/1e6,2),round(f[1]/1e3)) for f in lo]); LO+=lo; NO+=no
if not LO: sys.exit()
L=sum(f[1] for f in LO)/len(LO)/1e3; M=sum(f[1] for f in NO)/len(NO)/1e3
print('%d long, mean %.1f ms; %d normal, mean %.1f ms; to explain %.1f ms'%(len(LO),L,len(NO),M,L-M))
for i,title in((4,'running on the chain, by thread'),(3,'waiting on the chain'),(2,'running on the chain, by function (inclusive)')):
    A,B=Co.Counter(),Co.Counter(); H=Co.Counter()
    for f in LO:
        for k,v in f[i].items(): A[k]+=v/len(LO)/1e3; H[k]+=v>1500
    for f in NO:
        for k,v in f[i].items(): B[k]+=v/len(NO)/1e3
    print('\n'+title+': long / normal / more, ms a frame; in how many of the long ones over 1.5 ms')
    for k in sorted(set(A)|set(B),key=lambda k:B[k]-A[k])[:45 if i==2 else 16]:
        if A[k]-B[k]>.15: print('%7.2f %7.2f %+7.2f  %3d  %s'%(A[k],B[k],A[k]-B[k],H[k],k))

print('\nEach frame over 49 ms: what it has more of than a normal one (ms)')
Bn=[Co.Counter(),Co.Counter()]
for f in NO:
    for q,i in enumerate((3,2)):
        for k,v in f[i].items(): Bn[q][k]+=v/len(NO)/1e3
GEN=re.compile(r'^(std|core|alloc)::|closure|thread_start|T:2215ea0|title_start')
for f in sorted(LO,key=lambda f:-f[1]):
    if f[1]<49000: continue
    g=lambda k: float((re.search(k+r'=([\d.]+)',f[5]) or [0,0])[1])
    print('%4.0f ms at %5.2f s | log: present %.0f prep %.0f thin wait %.0f copies %.1f making %d'%(f[1]/1e3,f[0]/1e6,g('present_ms'),g(' prep_ms'),g('thin_wait_ms'),g('copies_ms'),g('making')))
    for q,i in enumerate((3,2)):
        X=sorted(((v/1e3-Bn[q][k],k) for k,v in f[i].items() if not GEN.search(k)),reverse=True)[:4 if q==0 else 7]
        print('     '+('waits: ' if q==0 else 'runs:  ')+'; '.join('%+.1f %s'%(v,k[-95:]) for v,k in X if v>1.5))
