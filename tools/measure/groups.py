"""CPU of the whole game by thread family and of named parts of ours, ms a frame (12/26). usage: groups.py <pack> <fps> [regex=name ...]"""
import pickle,re,sys,collections as C
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); F,st,N=D['F'],D['st'],D['names']; cs=D['cs']; u=1/((max(c[0] for c in cs)-min(c[0] for c in cs))/1e6*fps)
fam=lambda n:re.sub(r'[-_ #]*\d+$','',n or '?'); T=C.Counter(fam(N.get(k[1])) for k in D['sm']); print('all %.0f ms'%(sum(T.values())*u)); print(', '.join('%s %.1f'%(n,c*u) for n,c in T.most_common(34)))
for a in sys.argv[3:]:
    r,_,n=a.partition('='); R=re.compile(r); hit={i for i,f in enumerate(F) if R.search(f)}; own=C.Counter(); top=C.Counter(); th=C.Counter(); tot=0
    for k in D['sm']:
        v=st.get(k)
        if not v: continue
        j=[i for i,x in enumerate(v) if x in hit]
        if j: tot+=1; own[F[v[0]].split('!')[0][:9]+'!'+re.sub(r'<.*','',F[v[0]].split('!',1)[-1])[-60:]]+=1; th[fam(N.get(k[1]))]+=1
    print('\n%.2f ms  %s   on: %s'%(tot*u,n or r,', '.join('%s %.2f'%(a,c*u) for a,c in th.most_common(4)))); [print('      %.2f %s'%(c*u,x)) for x,c in own.most_common(9)]
