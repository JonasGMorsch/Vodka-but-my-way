"""The jobs on the chain that decides the frame time: which ones, how long, how often (12/24).
(this one: each hand-over of the chain, and what the waker did after it) usage: handovers.py <pack> <image.dll> <base hex>"""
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
end,tid=m[-1]; stop=m[0][0]; t=end; J=collections.defaultdict(list); fr=(end-stop)/1e6*36.0; H=collections.Counter(); hop=0; O=[]; W=[27876,55840,7492,50792,47396,43680,55644,3348]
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
        if r[q][1] and r[q][1]!=tid: O.append((r[q][0],r[q][1],tid,x)); tid=r[q][1]; hop+=1; continue
        t=prev
    else: t=prev

kind=lambda t:'worker' if t in W else 'pool5' if t in (42120,45532,33900,16500,55524) else (N.get(t) or '?') if N.get(t,'Unknown') not in ('Unknown','') else 'game'
kind=(lambda k:lambda t:re.sub(r'[-_ ]?\d+$','',k(t)))(kind)
C=collections.defaultdict(list)
for r,w,t,x in O:   # waker w wakes t at r; t begins at x. how long does w run on?
    v=run[w]; i=bisect.bisect_right(RS[w],r)-1; on_=v[i][1]-r if i>=0 and v[i][1]>r else 0
    C[kind(w)+' -> '+kind(t)].append((on_,x-r))
print('%.0f frames, %.1f hand-overs a frame, start delay all %.2f ms a frame'%(fr,hop/fr,sum(x-r for r,w,t,x in O)/1e3/fr))
print('  a frame  delay p50 us  ms a frame   waker stops within 5 / 20 / 50 / 200 us of waking   who')
A=[z for v in C.values() for z in v]
for k,v in [('ALL',A)]+sorted(C.items(),key=lambda z:-len(z[1]))[:14]:
    n=len(v); s_=sorted(z[1] for z in v); print('  %6.2f     %5.0f       %5.2f       %s     %s'%(n/fr,s_[n//2],sum(s_)/1e3/fr,' / '.join('%3.0f%%'%(100*sum(z[0]<=q for z in v)/n) for q in (5,20,50,200)),k))
q=[z for z in O if z[1] in W and z[2] in W]; quick=0; ms=0
for r,w,t,x in q:
    v=run[w]; i=bisect.bisect_right(RS[w],r)-1
    if i>=0 and v[i][1]-r<=20: quick+=1; ms+=x-r
print('worker to worker where the waker then stops at once: %.1f a frame, %.2f ms of delay a frame'%(quick/fr,ms/1e3/fr))
