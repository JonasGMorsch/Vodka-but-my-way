# 12/27: our own code by inclusive and own time, ms a frame. usage: ours_flat.py <pkl> <fps> [rows=60]
import pickle,sys,re,collections as C
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); rows=int(sys.argv[3]) if len(sys.argv)>3 else 60; A,B=2e6,15e6; F,st=D['F'],D['st']; t0=min(c[0] for c in D['cs']); n=(B-A)/1e6*fps
def nm(q):
    for _ in range(5): q=re.sub(r'<[^<>]*>','',q)
    return q.replace('larp-134-v6.exe!','').replace('hustler_pc::','')[-70:]
N=[nm(q) for q in F]; mine=['larp-134-v6.exe!' in q for q in F]; I=C.Counter(); O=C.Counter(); K=re.compile('^ntoskrnl|^Ki|^Rtl|^Nt|^Ke')
for k in D['sm']:
    if not A<=k[0]-t0<B: continue
    v=st.get(k)
    if not v: continue
    if mine[v[0]]: O[N[v[0]]]+=1
    for x in set(N[i] for i in v if mine[i]): I[x]+=1
print('own ms, inclusive ms'); [print('%7.2f %7.2f  %s'%(O[k]/n,I[k]/n,k)) for k,_ in O.most_common(rows)]
print('\ninclusive'); [print('%7.2f %7.2f  %s'%(O[k]/n,c/n,k)) for k,c in I.most_common(rows)]
