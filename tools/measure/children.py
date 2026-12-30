"""What named functions spend directly and in what they call, on the list workers (12/25), ms a frame. usage: children.py <pack> <fps> <function end> ..."""
import sys,pickle,re,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); F,N,st=D['F'],D['names'],D['st']; fps=float(sys.argv[2])
def cl(f):
    f=f.split('!',1)[1] if f.startswith('larp-134') else f; p=None
    while p!=f: p=f; f=re.sub(r'<[^<>]*>','',f)
    return f[-66:]
C=[cl(f) for f in F]; span=(max(c[0] for c in D['cs'])-min(c[0] for c in D['cs']))/1e6
L={t for t,n in N.items() if n.startswith('larp-list')}; S=[st.get(k) or () for k in D['sm'] if k[1] in L]
for w in sys.argv[3:]:
    I={i for i,c in enumerate(C) if c.endswith(w)}; n=0; own=0; ch=Co.Counter()
    for v in S:
        for j,x in enumerate(v):
            if x in I:
                n+=1
                if j==0: own+=1
                else: ch[C[v[j-1]]]+=1
                break
    print('\n%s: %.1f ms a frame, itself %.1f'%(w,n/span/fps,own/span/fps)); [print('   %5.2f  %s'%(c/span/fps,f)) for f,c in ch.most_common(17)]
