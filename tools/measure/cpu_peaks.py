"""12/26: who fills the processor in its short peaks. usage: cpu_peaks.py <pack.pkl> [window ms=20] [share of logical cores that is a peak=0.8]
Samples are 1 ms of one core. Windows of the game's own samples; the peaks against all the rest, by the thread's root function of ours or the title's and by leaf."""
import sys,pickle,re,collections as C,statistics as S
D=pickle.load(open(sys.argv[1],'rb')); W=float(sys.argv[2])*1000 if len(sys.argv)>2 else 20000; P=float(sys.argv[3]) if len(sys.argv)>3 else .8
F,st,N=D['F'],D['st'],D['names']; w=C.defaultdict(list)
for k in D['sm']: w[int(k[0]//W)].append(k)
b=sorted(w); full={x:len(w[x])/(W/1000) for x in b}; v=sorted(full.values()); print('windows',len(b),'cores busy by the game: middle %.1f, 95%% %.1f, most %.1f of 36'%(S.median(v),v[int(.95*len(v))],v[-1]))
pk=[x for x in b if full[x]>=36*P]; print('peaks',len(pk),'at s:',' '.join('%.2f(%.0f)'%(x*W/1e6,full[x]) for x in pk[:60]))
sh=lambda f:re.sub(r'<[^<>]*>','',re.sub(r'<[^<>]*>','',f)).replace('larp-134-v6.exe!','')[-74:]
def tell(ws,key,n=22):
    c=C.Counter()
    for x in ws:
        for k in w[x]: c[key(k)]+=1
    return c
own=lambda f:re.search(r'larp_|vodka|hustler_pc',f)
def root(k):
    s=st.get(k); nm=N.get(k[1],'?')
    if not s: return nm+' | ?'
    o=[F[i] for i in s if own(F[i])]; return nm[:16]+' | '+(sh(o[-1]) if o else 'title/system')
def leaf(k): s=st.get(k); return sh(F[s[0]]) if s else '?'
rest=[x for x in b if x not in set(pk)]
for name,key in(('by thread and outermost function of ours',root),('by the function that runs',leaf)):
    a,z=tell(pk,key),tell(rest,key); na,nz=max(len(pk),1)*W/1000,max(len(rest),1)*W/1000
    print('\n'+name+': cores in the peaks, cores else'); 
    for k,_ in sorted(a.items(),key=lambda t:-(t[1]/na-z[t[0]]/nz))[:20]: print('%6.2f %6.2f  %s'%(a[k]/na,z[k]/nz,k))
