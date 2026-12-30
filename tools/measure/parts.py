"""A function's time split by what it calls directly, each once, down to a depth (12/26). ms a frame. usage: parts.py <pack> <fps> <regex> [depth=2] [least=0.8]"""
import pickle,re,sys,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); R=re.compile(sys.argv[3]); DEP=int(sys.argv[4]) if len(sys.argv)>4 else 2; LEAST=float(sys.argv[5]) if len(sys.argv)>5 else .8
F,st,cs=D['F'],D['st'],D['cs']; u=1/((max(c[0] for c in cs)-min(c[0] for c in cs))/1e6*fps)
B=[('T:'+f[-14:] if 'nknown' in f else re.sub(r'\{impl#\d+\}::|impl\$\d+::','',re.sub(r'<.*','',f.replace('larp-134-v6.exe!','')))) for f in F]
hit={i for i,b in enumerate(B) if R.search(b)}
tree=lambda:[0,Co.defaultdict(tree)]
root=tree()
for k in D['sm']:
    v=st.get(k)
    if not v: continue
    h=[i for i,x in enumerate(v) if x in hit]
    if not h: continue
    n=root; n[0]+=1
    for x in v[h[-1]-1::-1] if h[-1] else ():
        n=n[1][B[x]]; n[0]+=1
        if False: break
def show(n,d,pre):
    kids=sorted(n[1].items(),key=lambda q:-q[1][0]); own=n[0]-sum(c[0] for _,c in kids)
    if d>=0:
        for a,c in kids:
            if c[0]*u<LEAST: continue
            print('%7.2f %s%s'%(c[0]*u,pre,a[-90:])); show(c,d-1,pre+'   ')
        if kids and own*u>=LEAST: print('%7.2f %s(itself)'%(own*u,pre))
print('%.2f in all'%(root[0]*u)); show(root,DEP,'')
