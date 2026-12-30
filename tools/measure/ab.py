"""One traced drive with LARP_AB: each switch on against off, ms a frame of our functions and of the whole (12/26).
usage: ab.py <pack> <run's victory.log> [regex=name ...]     The first 80 ms after each turn are left out."""
import pickle,re,sys,collections as Co,math
D=pickle.load(open(sys.argv[1],'rb')); t0=D['t0']   # unix ms of the trace's time 0
W=[a.partition('=')[::2] for a in sys.argv[3:]] or [(w,n) for n,w in (('stand','State::stand$'),('stage_lists','State::stage_lists$'),('bind','State::bind$'),('list_entry_new','list_entry_new$'),('table_constants','table_constants$'),('set_table','set_table_noted_count$'))]
L=[]; names=None
for l in open(sys.argv[2],encoding='utf-8',errors='replace'):
    m=re.search(r'ab\|([^|]+)\|([01]+)\|(\d+)\|([\d: ]+)',l)
    if m: f=[tuple(map(int,x.split(':'))) for x in m[4].split()]; names=m[1].split('+'); L.append((m[2],int(m[3]),f))
if not L: sys.exit('no ab| lines in the log')
S=[]                                  # stretches inside the trace: start, end in the trace's us, ways, frames counted after the cut
cs=D['cs']; lo,hi=min(c[0] for c in cs),max(c[0] for c in cs); CUT=80000
for w,end,f in L:
    e=(end-t0)*1000; b=e-sum(x[0] for x in f)
    if b<lo or e>hi: continue
    t=b; n=0
    for us,_,_ in f:
        t+=us
        if t-us>=b+CUT: n+=1
    kept=sum(us for us,_,_ in f[len(f)-n:]) if n else 0
    if n>3: S.append((e-kept,e,w,n,sum(d for _,d,_ in f[len(f)-n:])))
F,st=D['F'],D['st']; G=[re.sub(r'<.*','',x.split('!',1)[-1]) for x in F]; our=[x.startswith('larp-134') for x in F]; H=[[bool(re.search(r,g)) for r,_ in W] for g in G]
import bisect
B=[s[0] for s in S]; cnt=[Co.Counter() for _ in S]
for k in D['sm']:
    i=bisect.bisect_right(B,k[0])-1
    if i<0 or k[0]>=S[i][1]: continue
    c=cnt[i]; c['all']+=1; v=st.get(k)
    if not v: continue
    if our[v[0]]: c['our exe']+=1
    for j,(_,n) in enumerate(W):
        if any(H[x][j] for x in v): c[n]+=1
print(len(S),'stretches,',sum(s[3] for s in S),'frames in the trace')
keys=['all','our exe']+[n for _,n in W]
import numpy as np
# One fit of all stretches: ms a frame = scene (base + draws + drift over the trace, up to its square) + a part for each switch.
# The scene moves on between stretches, so plain on/off means mislead (user, 12/26).
n=np.array([s[3] for s in S],float); dr=np.array([s[4] for s in S])/n; t=np.array([(s[0]+s[1])/2 for s in S],float); t=(t-t.mean())/(np.ptp(t)/2)
X=np.column_stack([np.ones(len(S)),(dr-dr.mean())/1000,t,t*t]+[[int(s[2][a])-.5 for s in S] for a in range(len(names))]); w=np.sqrt(n/n.mean())
print('%.0f draws a frame, %.0f to %.0f between stretches; ms a frame, change with the switch ON; <-- where it is over twice its error'%(dr.mean(),dr.min(),dr.max()))
print('%-20s %8s'%('','all')+''.join(' %20s'%x.replace('LARP_','')[:20] for x in names))
for q in keys:
    y=np.array([cnt[i][q] for i in range(len(S))])/n; A=X*w[:,None]; b,*_=np.linalg.lstsq(A,y*w,rcond=None); r=y*w-A@b
    e=np.sqrt(np.diag(np.linalg.inv(A.T@A))*(r@r)/(len(S)-X.shape[1]))
    print('%-20s %8.2f'%(q,y.mean())+''.join(' %+8.2f +-%4.2f %-4s'%(b[4+a],e[4+a],'<--' if abs(b[4+a])>2*e[4+a] else '') for a in range(len(names))))
# all drives' frames of the log, not only the traced ones: frame times by switch
for a,name in enumerate(names):
    r={w:[us for ww,_,f in L for us,_,_ in f[3:] if ww[a]==w] for w in '01'}
    print('%s frames off %d: %.2f ms, on %d: %.2f ms (median, whole run)'%(name,len(r['0']),sorted(r['0'])[len(r['0'])//2]/1000 if r['0'] else 0,len(r['1']),sorted(r['1'])[len(r['1'])//2]/1000 if r['1'] else 0))
