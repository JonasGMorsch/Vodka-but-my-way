"""The stretches of a frame where the job workers have nothing to do, and what runs in them (12/24).
usage: py -3.11 -I narrow_phases.py <pack.pkl> <image.dll> <image base hex> <fps> <most workers running=2>"""
import sys,pickle,bisect,collections,re,struct
D=pickle.load(open(sys.argv[1],'rb')); d=open(sys.argv[2],'rb').read(); base=int(sys.argv[3],16); fps=float(sys.argv[4]); K=int(sys.argv[5]) if len(sys.argv)>5 else 2
F=D['F'];N=D['names'];st=D['st']
pe=struct.unpack_from('<I',d,60)[0]; ns=struct.unpack_from('<H',d,pe+6)[0]; so=struct.unpack_from('<H',d,pe+20)[0]; pr,ps=struct.unpack_from('<II',d,pe+24+112+24); sec=[struct.unpack_from('<8sIIII',d,pe+24+so+40*i) for i in range(ns)]
off=lambda r: next((r-q[2]+q[4] for q in sec if q[2]<=r<q[2]+max(q[1],q[3])),None)
o=off(pr); R=sorted(x for x in (struct.unpack_from('<III',d,o+12*i) for i in range(ps//12)) if x[0]); S0=[x[0] for x in R]; memo={}
def root(a):
    if a in memo: return memo[a]
    i=bisect.bisect_right(S0,a)-1; g=R[i] if i>=0 and a<R[i][1] else None; r=a&~0xff
    if g:
        for _ in range(8):
            u=off(g[2])
            if u is None or not d[u]>>3&4: break
            g=struct.unpack_from('<III',d,u+4+2*((d[u+2]+1)&~1))
        r=g[0]
    memo[a]=r; return r
def nm(f):
    m=re.match(r'"Unknown"!0x([0-9a-f]+)$',f)
    if m:
        a=int(m[1],16)-base
        return 'T:%x'%root(a) if 0<=a<0xb06d000 else '?'
    f=re.sub(r'<[^<>]*>','',f.replace('larp-134-v6.exe!','')); return f[-46:]
NM=[nm(f) for f in F]
LOOP='T:%x'%root(0x221c29c)
# workers = threads whose stacks hold the job loop, busiest wakes first: the 8 with most switches
c=collections.Counter()
for (t,tid),v in st.items():
    if any(NM[i]==LOOP for i in v[-6:]): c[tid]+=1
sw=collections.Counter(new for t,new,old,cpu,why in D['cs'] if new in c); P=[t for t,_ in sw.most_common(8)]; print('workers',P,'all job threads',len(c))
S=set(P); on=set(); T=[];lv=[]; lvl=collections.Counter(); last=None
for t,new,old,cpu,why in D['cs']:
    if last is not None: lvl[len(on)]+=t-last
    last=t
    ch=False
    if old in S and old in on: on.discard(old); ch=True
    if new in S: on.add(new); ch=True
    if ch: T.append(t); lv.append(len(on))
span=D['cs'][-1][0]-D['cs'][0][0]; fr=span/1e6*fps
print('workers at work, ms a frame:',' '.join('%d:%.1f'%(k,v/1e3/fr) for k,v in sorted(lvl.items())))
smp=D['sm']; per=span/1e3/fr/ (len({x for x,_ in smp}) or 1)
at=lambda t: lv[max(0,bisect.bisect_right(T,t)-1)]
IN=collections.Counter(); JOB=collections.Counter(); TH=collections.Counter(); n=0; ms=1.0  # one sample = 1 ms of one processor
short=re.compile(r'[\s_#:-]*\d+$')
for t,tid in smp:
    if at(t)>K: continue
    v=[NM[i] for i in st.get((t,tid),()) if not F[i].startswith(('ntoskrnl','ntdll','KernelBase'))]
    g=('worker' if tid in S else 'job thread' if tid in c else short.sub('',N.get(tid,'?')) if N.get(tid) not in ('Unknown','',None) else 'game other'); TH[g]+=1
    if tid in c or g=='title-main':
        for q in set(v): IN[(g,q)]+=1
        if LOOP in v: i=v.index(LOOP); JOB[(g,' < '.join(v[max(0,i-3):i]))]+=1
print('\nin those stretches (<= %d workers), by thread, processor ms a frame'%K); [print('  %6.2f  %s'%(v*ms/fr,k)) for k,v in TH.most_common(16)]
print('\njobs (called by the job loop; innermost first)'); [print('  %6.2f  %-10s %s'%(v*ms/fr,k[0],k[1])) for k,v in JOB.most_common(28)]
print('\ninclusive'); [print('  %6.2f  %-10s %s'%(v*ms/fr,k[0],k[1])) for k,v in IN.most_common(45)]
