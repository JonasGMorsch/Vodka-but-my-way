"""Who calls a function of ours, over the samples that lie in it (12/25): CPU ms a frame by the callers above it.
usage: py -3.11 -I top_callers.py <pack.pkl> <fps> <rows> <regex of the function's name> [depth]"""
import sys,pickle,re,collections as C
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); rows=int(sys.argv[3]); R=re.compile(sys.argv[4]); dep=int(sys.argv[5]) if len(sys.argv)>5 else 2
F,st=D['F'],D['st']; T=[c[0] for c in D['cs']]; sec=(max(T)-min(T))/1e6; w=1/(sec*fps)
def s(f):
    f=f.replace('larp-134-v6.exe!',''); p=None
    while p!=f: p=f; f=re.sub(r'<[^<>]*>','',f)
    return f[-64:]
hit={i for i,f in enumerate(F) if f.startswith('larp-134') and R.search(s(f))}; n=0; K=C.Counter(); L=C.Counter()
for k in D['sm']:
    v=st.get(tuple(k[:2]))
    if v and v[0] in hit:
        n+=1; j=1
        while j<len(v) and v[j] in hit: j+=1
        K[' < '.join(s(F[i]) for i in v[j:j+dep])]+=1; L[s(F[v[0]])]+=1
print('%.2f ms a frame over %.1f s (1 ms samples: each %.3f ms) in:'%(n*w,sec,w),', '.join('%s %.2f'%(k,c*w) for k,c in L.most_common(8)))
for k,c in K.most_common(rows): print('  %6.3f  %s'%(c*w,k))
