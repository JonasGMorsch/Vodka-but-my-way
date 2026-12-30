"""12/27: the busiest single thread (and the busiest logical processor) in short steps, as the overlay's 'busiest' shows it, and what that thread ran then.
usage: busy_thread.py <pack.pkl> [step ms=100] [from share=0.85]. From the switches, so exact, not sampled."""
import sys,pickle,re,collections as C,statistics as S
D=pickle.load(open(sys.argv[1],'rb')); W=float(sys.argv[2])*1000 if len(sys.argv)>2 else 100000.; P=float(sys.argv[3]) if len(sys.argv)>3 else .85
F,st,N=D['F'],D['st'],D['names']; T=C.defaultdict(float); U=C.defaultdict(float); on={}
def add(d,k,a,b):
    while a<b: w=int(a//W); e=min(b,(w+1)*W); d[k,w]+=e-a; a=e
for t,new,old,cpu,*_ in sorted(D['cs'],key=lambda x:x[0]):
    if cpu in on:
        tid,a=on[cpu]
        if tid and tid in N: add(T,tid,a,t)
        if tid: add(U,cpu,a,t)
    on[cpu]=(new,t)
def best(d):
    b={}
    for (k,w),v in d.items():
        if v>b.get(w,(0,0))[0]: b[w]=(v,k)
    return b
bt,bu=best(T),best(U); ws=sorted(bt)[1:-1]
for name,b in(('one thread of the game',bt),('one logical processor, anything on it',bu)):
    v=sorted(b[w][0]/W for w in ws if w in b); print('%s: middle %.0f%%, 95%% of the time under %.0f%%, most %.0f%%'%(name,100*S.median(v),100*v[int(.95*len(v))],100*v[-1]))
who=C.Counter(N[bt[w][1]]+'/'+str(bt[w][1]) for w in ws if bt[w][0]>=P*W); print('steps of %d ms with a thread at %d%% or more: %d of %d:'%(W/1000,100*P,sum(who.values()),len(ws)),who.most_common(12))
sh=lambda f:re.sub(r'<[^<>]*>','',re.sub(r'<[^<>]*>','',f)).replace('larp-134-v6.exe!','')[-80:]
hot={(bt[w][1],w) for w in ws if bt[w][0]>=P*W}; tids={k for k,_ in hot}; leaf=C.defaultdict(C.Counter); root=C.defaultdict(C.Counter)
for k in D['sm']:
    if (k[1],int(k[0]//W)) in hot and st.get(k):
        s=st[k]; leaf[k[1]][sh(F[s[0]])]+=1
        for f in {sh(F[x]) for x in s}: root[k[1]][f]+=1
for tid in sorted(tids,key=lambda t:-sum(leaf[t].values()))[:4]:
    n=sum(leaf[tid].values()) or 1; print('\n%s/%d, %d samples; at s: %s'%(N[tid],tid,n,' '.join('%.1f'%(w*W/1e6) for t,w in sorted(hot,key=lambda x:x[1]) if t==tid)[:300]))
    print('  runs:'); [print('   %4.0f%% %s'%(100*c/n,f)) for f,c in leaf[tid].most_common(12)]
    print('  under:'); [print('   %4.0f%% %s'%(100*c/n,f)) for f,c in root[tid].most_common(28)]
