"""Two packed traces side by side (12/25): CPU ms of our own exe per second of trace, inclusive and self, by function.
usage: pack_compare.py <pack A> <pack B> [<regex of functions>|top]   (top: the largest differences in self time)"""
import sys,pickle,re,collections as Co
def load(p):
    D=pickle.load(open(p,'rb')); F,st=D['F'],D['st']
    def cl(f):
        f=f.replace('larp-134-v6.exe!',''); q=None
        while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
        return f[-75:]
    C=[cl(f) for f in F]; own,inc=Co.Counter(),Co.Counter(); n=0
    for k in D['sm']:
        v=st.get(k)
        if not v: continue
        n+=1; own[C[v[0]]]+=1
        for f in {C[x] for x in v}: inc[f]+=1
    span=(max(c[0] for c in D['cs'])-min(c[0] for c in D['cs']))/1e6
    miss=len(D['sm'])/max(n,1)   # samples whose stack was lost
    return own,inc,miss/span,len(D['sm'])/span
a,b=load(sys.argv[1]),load(sys.argv[2]); w=sys.argv[3] if len(sys.argv)>3 else 'top'
print('all of the game: %.0f and %.0f ms of CPU a second'%(a[3],b[3]))
if w=='top':
    d=sorted(((b[0][f]*b[2]-a[0][f]*a[2]),f) for f in set(a[0])|set(b[0]))
    for x,f in d[:22]+d[-22:]: print('%+7.1f  %7.1f %7.1f  %s'%(x,a[0][f]*a[2],b[0][f]*b[2],f))
else:
    for f in sorted((f for f in set(a[1])|set(b[1]) if not f.startswith('"') and re.search(w,f)),key=lambda f:-(a[1][f]*a[2]+b[1][f]*b[2]))[:40]:
        print('incl %7.1f %7.1f  self %7.1f %7.1f  %s'%(a[1][f]*a[2],b[1][f]*b[2],a[0][f]*a[2],b[0][f]*b[2],f))
