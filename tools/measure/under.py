# what runs under a function, as a tree by inclusive time, plus how long its stretches are. usage: under.py <pkl> <regex root> [min percent=3] [max depth=9] [from s] [to s]
import pickle,re,sys,collections as C
D=pickle.load(open(sys.argv[1],'rb')); F,st,cs=D['F'],D['st'],D['cs']; R=re.compile(sys.argv[2]); mi=float(sys.argv[3]) if len(sys.argv)>3 else 3; md=int(sys.argv[4]) if len(sys.argv)>4 else 9
a,b=(float(sys.argv[5]),float(sys.argv[6])) if len(sys.argv)>6 else (0,1e9); t0=min(c[0] for c in cs)
def nm(f):
    for _ in range(5): f=re.sub(r'<[^<>]*>','',f)
    return f.replace('larp-134-v6.exe!','').replace('hustler_pc::','')[-80:]
N=[nm(f) for f in F]; root={i for i,f in enumerate(N) if R.search(f)}; T=C.Counter(); own=C.Counter(); times=[]; n=0
for k in D['sm']:
    if not a<=(k[0]-t0)/1e6<b: continue
    v=st.get(k)
    if not v: continue
    j=next((i for i in range(len(v)-1,-1,-1) if v[i] in root),None)
    if j is None: continue
    n+=1; times.append((k[1],k[0])); p=tuple(N[x] for x in v[j::-1]); 
    for d in range(1,min(len(p),md)+1): T[p[:d]]+=1
    own[p[:md]]+=0
def show(p,d):
    for q,c in sorted(((q,c) for q,c in T.items() if len(q)==len(p)+1 and q[:len(p)]==p),key=lambda x:-x[1]):
        if 100*c/n>=mi: print('%5.1f%% %s%s'%(100*c/n,'  '*d,q[-1])); show(q,d+1)
print(n,'samples'); show((),0); times.sort(); L=C.Counter(); s=None; e=None
for t,x in times:
    if s and s[0]==t and x-e<2200: e=x; continue
    if s: L[round((e-s[1])/1000)]+=1
    s=(t,x); e=x
print('stretches by length in ms:',sorted(L.items()))
