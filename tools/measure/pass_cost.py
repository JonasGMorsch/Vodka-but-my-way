"""12/27: what the time of a pass goes to: its stretches' times against the card's own counts in them (LARP_PC_RENDER_COUNTS=1). usage: pass_cost.py <file> [least targets=5]"""
import sys,numpy as np,collections as C
N={};G=C.defaultdict(list)
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    if l[0]=='K': _,k,n=l.rstrip('\n').split(' ',2); N[k]=n
    elif l[0]=='G': p=l.split(); G[p[1]].append([float(x) for x in p[2:]]) if len(p)==8 else None
least=int(sys.argv[2]) if len(sys.argv)>2 else 5
def show(title,X):
    X=np.array(X); X=X[X[:,0]<20]; y=X[:,0]; A=np.c_[np.ones(len(X)),X[:,1]/1e3,X[:,2]/1e6,X[:,3]/1e6,X[:,5]/1e6]
    from numpy.linalg import lstsq
    # not below nothing: leave out what comes out negative
    use=list(range(5))
    while True:
        c,*_=lstsq(A[:,use],y,rcond=None)
        if (c>=0).all() or len(use)==1: break
        use.pop(int(np.argmin(c)))
    full=np.zeros(5); full[use]=c; m=A.mean(0); r=y-A@full
    print('%s: %d stretches, %.3f ms each; draws %.0f, mesh threads %.0f k, triangles %.0f k (%.0f%% not cut), pixels %.0f k; fit %.0f%%'%(title,len(X),y.mean(),X[:,1].mean(),X[:,2].mean()/1e3,X[:,3].mean()/1e3,100*X[:,4].sum()/max(X[:,3].sum(),1),X[:,5].mean()/1e3,100*(1-r.var()/y.var())))
    for n,u,i in (('begin and end','ms',0),('draws','us each',1),('mesh threads','ns each',2),('triangles','ns each',3),('pixels','ns each',4)): print('   %-14s %7.3f %-8s = %4.1f%% of the time'%(n,full[i]*(1 if i else 1),u,100*full[i]*m[i]/y.mean()))
def t(n): return n.count(':Target')
show('passes with %d targets and depth'%least,[x for k,v in G.items() if t(N.get(k,''))>=least and ':Depth' in N.get(k,'') for x in v])
show('only depth',[x for k,v in G.items() if t(N.get(k,''))==0 and ':Depth' in N.get(k,'') for x in v])
