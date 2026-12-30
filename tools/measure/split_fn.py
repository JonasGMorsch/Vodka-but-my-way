"""What one function's time is (12/25): inclusive below it, self, callers, ms a second. usage: split_fn.py <pack> <regex> [...]"""
import pickle,re,sys,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); F,st=D['F'],D['st']
span=(max(c[0] for c in D['cs'])-min(c[0] for c in D['cs']))/1e6
B=[re.sub(r'<.*','',f.replace('larp-134-v6.exe!','')) for f in F]; T=['title' if 'Unknown' in f else b[-54:] for f,b in zip(F,B)]
S=[v for v in (st.get(k) for k in D['sm']) if v]; r=lambda c,n:'  '.join('%s %.1f |'%(a,m/span) for a,m in c.most_common(n))
for w in sys.argv[2:]:
    L={i for i,b in enumerate(B) if re.search(w,b)}; C=Co.Counter(); I=Co.Counter(); P=Co.Counter(); t=0
    for v in S:
        h=[i for i,x in enumerate(v) if x in L]
        if not h: continue
        t+=1; C[T[v[0]]]+=1; P[T[v[h[-1]+1]] if h[-1]+1<len(v) else '?']+=1
        for x in {T[x] for x in v[:h[0]]}: I[x]+=1
    print('=== %s %.0f\n incl %s\n self %s\n from %s'%(w,t/span,r(I,16),r(C,9),r(P,4)))
