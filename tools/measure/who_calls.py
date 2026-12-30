# who calls a function, by the nearest named callers. usage: who_calls.py <pkl> <fps> <regex>[,<regex>...] [rows=12] [depth=2]
import pickle,re,sys,collections as C
D=pickle.load(open(sys.argv[1],'rb')); F,st,cs=D['F'],D['st'],D['cs']; T=(max(c[0] for c in cs)-min(c[0] for c in cs))/1e6; u=1/(T*float(sys.argv[2]))
rows=int(sys.argv[4]) if len(sys.argv)>4 else 12; dep=int(sys.argv[5]) if len(sys.argv)>5 else 2
def nm(f):
    for _ in range(5): f=re.sub(r'<[^<>]*>','',f)
    return re.sub(r'^larp-134\S*?!','',f)[-70:]
N=[nm(f) for f in F]
for w in sys.argv[3].split(','):
    R=re.compile(w); c=C.Counter(); n=0
    ids={i for i,f in enumerate(N) if R.search(f)}
    for k in D['sm']:
        v=st.get(k)
        if not v or v[0] not in ids: continue
        n+=1; j=1
        while j<len(v) and v[j] in ids: j+=1
        c[' < '.join(N[x] for x in v[j:j+dep])]+=1
    print('== %s: %.2f ms a frame'%(w,n*u)); [print('  %6.2f  %s'%(x*u,a)) for a,x in c.most_common(rows)]
