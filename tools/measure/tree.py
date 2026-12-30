"""Time below one function as a tree, ms a frame (12/26). usage: tree.py <pack> <fps> <regex of the root> [least ms] [depth]"""
import pickle,re,sys
D=pickle.load(open(sys.argv[1],'rb')); f=float(sys.argv[2]); W=re.compile(sys.argv[3]); least=float(sys.argv[4]) if len(sys.argv)>4 else 1.0; deep=int(sys.argv[5]) if len(sys.argv)>5 else 6
F,st,cs=D['F'],D['st'],D['cs']; u=1/((max(c[0] for c in cs)-min(c[0] for c in cs))/1e6*f)
def nm(x):
    m,_,g=x.partition('!'); g=re.sub(r'<.*','',g) or g
    return g if m.startswith('larp-134') else m[:14]+'!'+g[:60]
G=[nm(x) for x in F]; root=[bool(W.search(g)) for g in G]
T={}
def node(): return [0,0,{}]
R=node()
for k in D['sm']:
    v=st.get(k)
    if not v: continue
    i=next((i for i in range(len(v)-1,-1,-1) if root[v[i]]),None)
    if i is None: continue
    n=R; n[0]+=1; last=None
    for x in v[:i][::-1]:
        g=G[x]
        if g==last or 'closure' in g: continue
        last=g; n=n[2].setdefault(g,node()); n[0]+=1
    n[1]+=1
def show(n,name,d):
    print('%s%7.2f  own %6.2f  %s'%('  '*d,n[0]*u,n[1]*u,name[-90:]))
    if d<deep:
        for g,c in sorted(n[2].items(),key=lambda x:-x[1][0]):
            if c[0]*u>=least: show(c,g,d+1)
show(R,sys.argv[3],0)
