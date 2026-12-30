# inclusive ms a frame of functions matching each pattern, with who calls the first match. usage: incl.py <pkl> <fps> <regex,regex,...> [rows=8]
import pickle,re,sys,collections as C
D=pickle.load(open(sys.argv[1],'rb')); F,st,cs=D['F'],D['st'],D['cs']; T=(max(c[0] for c in cs)-min(c[0] for c in cs))/1e6; u=1/(T*float(sys.argv[2])); rows=int(sys.argv[4]) if len(sys.argv)>4 else 8
def nm(f):
    for _ in range(5): f=re.sub(r'<[^<>]*>','',f)
    return f.replace('larp-134-v6.exe!','').replace('hustler_pc::','')[-76:]
N=[nm(f) for f in F]
for w in sys.argv[3].split(','):
    ids={i for i,f in enumerate(N) if re.search(w,f)}; c=C.Counter(); n=0
    for k in D['sm']:
        v=st.get(k)
        if not v: continue
        j=next((i for i in range(len(v)-1,-1,-1) if v[i] in ids),None)
        if j is None: continue
        n+=1; c[N[v[j+1]] if j+1<len(v) else '-']+=1
    print('== %s: %.2f ms a frame'%(w,n*u)); [print('   %6.2f %s'%(x*u,a)) for a,x in c.most_common(rows)]
