"""The jobs on the chain that decides the frame time: which ones, how long, how often (12/24).
usage: chain_jobs.py <pack> <image.dll> <base hex>"""
import sys,pickle,bisect,collections,re,struct
a=sys.argv; D=pickle.load(open(a[1],'rb')); d=open(a[2],'rb').read(); base=int(a[3],16); F=D['F'];N=D['names'];st=D['st']
pe=struct.unpack_from('<I',d,60)[0]; ns=struct.unpack_from('<H',d,pe+6)[0]; so=struct.unpack_from('<H',d,pe+20)[0]; pr,ps=struct.unpack_from('<II',d,pe+24+112+24); sec=[struct.unpack_from('<8sIIII',d,pe+24+so+40*i) for i in range(ns)]
off=lambda r: next((r-q[2]+q[4] for q in sec if q[2]<=r<q[2]+max(q[1],q[3])),None)
o=off(pr); R=sorted(x for x in (struct.unpack_from('<III',d,o+12*i) for i in range(ps//12)) if x[0]); S0=[x[0] for x in R]; memo={}
def root(p):
    if p in memo: return memo[p]
    i=bisect.bisect_right(S0,p)-1; g=R[i] if i>=0 and p<R[i][1] else None; r=p&~0xff
    if g:
        for _ in range(8):
            u=off(g[2])
            if u is None or not d[u]>>3&4: break
            g=struct.unpack_from('<III',d,u+4+2*((d[u+2]+1)&~1))
        r=g[0]
    memo[p]=r; return r
def nm(f):
    m=re.match(r'"Unknown"!0x([0-9a-f]+)$',f)
    if m: p=int(m[1],16)-base; return 'T:%x'%root(p) if 0<=p<0xb06d000 else '?'
    f=re.sub(r'<[^<>]*>','',f.replace('larp-134-v6.exe!','')); return f[-40:]
NM=[nm(f) for f in F]; HOST=('ntoskrnl','ntdll','KernelBase','win32u','kernel32')
GEN={'T:221c1f0','T:2215ea0','T:2570310','T:4eaa040','T:63cd0','T:256fa70','T:26777b0','T:23e00f0','T:4f2aa50','T:537f810','T:6d8da0','vodka::title_opt::small_cuts::run_jobs'}
run=collections.defaultdict(list); on={}
for t,new,old,cpu,why in D['cs']:
    if old in on: run[old].append((on.pop(old),t))
    if new in N: on[new]=t
RS={t:[x for x,_ in v] for t,v in run.items()}
rd=collections.defaultdict(list)
for t,w,x,ours in D['rd']: rd[x].append((t,w if ours and w in N else 0))
RT={k:[x[0] for x in v] for k,v in rd.items()}
sm=collections.defaultdict(list)
for t,x in D['sm']: sm[x].append(t)
marks=sorted((t,tid) for (t,tid),v in st.items() if any('present' in F[i] for i in v)); m=[]
for t,tid in marks:
    if not m or t-m[-1][0]>12000: m.append((t,tid))
end,tid=m[-1]; stop=m[0][0]; t=end; J=collections.defaultdict(list); fr=(end-stop)/1e6*36.0; H=collections.Counter(); hop=0
while t>stop:
    v=run.get(tid); i=bisect.bisect_right(RS.get(tid,[]),t-1)-1
    if i<0: break
    x,y=v[i]
    if y<t: t=y; continue
    s=sm[tid][bisect.bisect_left(sm[tid],x):bisect.bisect_right(sm[tid],t)]; H['%s'%('<20us' if t-x<20 else '<50us' if t-x<50 else '<100us' if t-x<100 else '<250us' if t-x<250 else '<1ms' if t-x<1000 else '1ms+')]+=t-x
    if s:
        w=(t-x)/len(s); cur=None; acc=0
        for k in s:
            u=[NM[z] for z in st.get((k,tid),()) if not F[z].startswith(HOST)]; q=[z for z in u if z not in GEN and 'title_start' not in z]; key=(q[-1] if q else '?')+(' < game job' if 'T:221c1f0' in u else '')
            if key!=cur:
                if cur: J[cur].append(acc)
                cur=key; acc=0
            acc+=w
        if cur: J[cur].append(acc)
    t=x; r=rd.get(tid,[]); q=bisect.bisect_right(RT.get(tid,[]),x)-1; prev=v[i-1][1] if i else stop
    if q>=0 and r[q][0]>=prev:
        t=r[q][0]
        if r[q][1] and r[q][1]!=tid: tid=r[q][1]; hop+=1; continue
        t=prev
    else: t=prev
print('%.0f frames, %.0f hand-overs a frame; chain by length of the stretch on one thread, ms a frame:'%(fr,hop/fr),{k:round(v/1e3/fr,1) for k,v in H.items()})
print(' ms/frame  times/frame  p50 us  p90 us  what')
for k,v in sorted(J.items(),key=lambda z:-sum(z[1]))[:45]: s=sorted(v); print('  %6.2f   %6.2f     %6.0f  %6.0f  %s'%(sum(v)/1e3/fr,len(v)/fr,s[len(s)//2],s[int(len(s)*.9)],k))
