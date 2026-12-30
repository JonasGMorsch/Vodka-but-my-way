# 12/27: the callers above a function, as chains of the title's and our frames. usage: above.py <pkl> <fps> <regex> [levels=6] [rows=25]
import pickle,sys,re,collections as C
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); M=re.compile(sys.argv[3]); lv=int(sys.argv[4]) if len(sys.argv)>4 else 6; rows=int(sys.argv[5]) if len(sys.argv)>5 else 25
A,B=2e6,15e6; F,st=D['F'],D['st']; t0=min(c[0] for c in D['cs']); n=(B-A)/1e6*fps; T=C.Counter(); tot=0; Th=C.Counter()
def nm(q):
    m=re.search(r'0x([0-9a-f]+)$',q)
    if q.startswith('"Unk') and m: r=int(m[1],16)-0x7fff96fd0000; return '%x'%r if 0<=r<0x7800000 else q[-12:]
    for _ in range(5): q=re.sub(r'<[^<>]*>','',q)
    return q.replace('larp-134-v6.exe!','').replace('hustler_pc::','').split('!')[-1][-46:]
N=[nm(q) for q in F]
for k in D['sm']:
    if not A<=k[0]-t0<B: continue
    v=st.get(k)
    if not v: continue
    j=max((i for i,x in enumerate(v) if M.search(F[x])),default=None)
    if j is None: continue
    tot+=1; T[' < '.join(N[x] for x in v[j:j+lv])]+=1; Th[k[1]]+=1
print('%.2f ms a frame, threads:'%(tot/n),Th.most_common(6)); [print('  %6.2f  %s'%(c/n,k)) for k,c in T.most_common(rows)]
