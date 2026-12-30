"""Who calls a function, for the time on the function itself and below it (12/26): ms a frame by chain of callers. usage: callers.py <pack> <fps> <regex> [callers deep] [rows] [own]"""
import pickle,re,sys,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); R=re.compile(sys.argv[3]); N=int(sys.argv[4]) if len(sys.argv)>4 else 3; ROW=int(sys.argv[5]) if len(sys.argv)>5 else 14; OWN=len(sys.argv)>6
F,st,cs=D['F'],D['st'],D['cs']; u=1/((max(c[0] for c in cs)-min(c[0] for c in cs))/1e6*fps)
def nice(x):
    a,_,b=x.partition('!')
    return re.sub(r'<.*','',b)[-52:] if a.startswith('larp-134') else ('T ' if 'larp-image' in a else a[:12]+' ')+b[-14:]
G=[nice(x) for x in F]; hit=[bool(R.search(re.sub(r'<.*','',x.split('!',1)[-1]))) for x in F]; C=Co.Counter(); n=0
skip=re.compile(r'LocalKey|Option::|Once|closure|core::ops|with_borrow')
for k in D['sm']:
    v=st.get(k)
    if not v: continue
    h=[0] if (OWN and hit[v[0]]) else ([] if OWN else [i for i,x in enumerate(v) if hit[x]][-1:])
    if not h: continue
    n+=1; c=[]
    for x in v[h[0]+1:]:
        if not skip.search(G[x]) and (not c or c[-1]!=G[x]): c.append(G[x])
        if len(c)==N: break
    C[' < '.join(c)]+=1
print('%s: %.2f ms a frame'%(sys.argv[3],n*u))
for c,k in C.most_common(ROW): print('%6.2f  %s'%(k*u,c))
