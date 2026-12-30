"""12/27: how unevenly structures for rays are made, and what the geometry pass beside them pays. usage: build_bursts.py <file of single frames>[,more]"""
import sys,numpy as np
A=[]
for path in sys.argv[1].split(','):
    N={};r=[]
    for l in open(path,errors='replace'):
        p=l.split()
        if l[0]=='K': N[p[1]]=l.rstrip('\n').split(' ',2)[2]
        elif l[0]=='F' and p[-1].startswith('made='):
            m=[int(x) for x in p[-1][5:].split(',')]; g=b=o=0
            for x in p[5:-1]:
                a,v=x.split('='); n=N.get(a[1:],'?')
                if n.startswith('draws') and n.count(':Target')==6: g+=float(v)
                elif n=='structures for rays': b+=float(v)
            r.append((int(p[1]),float(p[2]),float(p[3]),g,b,*m))
    n=max(x[0] for x in r); A+=[x for x in r if x[0]>n//3 and 22<x[1]<60]
A=np.array(A,float); tri,cnt,upd=A[:,6],A[:,5],A[:,7]
print(len(A),'frames; made= columns middle/90/99/most:'); [print('  col %d: %s'%(k,np.percentile(A[:,5+k],[50,90,99,100]).round())) for k in range(7)]
print('new triangles a frame: %s'%np.histogram(tri,[0,1,5e3,1e4,2e4,4e4,6e4,8e4,1e5,1.5e5,3e5,1e9])[0]); top=np.sort(tri)[-20:]; print('the most:',top.astype(int))
print('mean %.0f, share of all triangles in the top 10%% of frames: %.0f%%'%(tri.mean(),100*np.sort(tri)[-len(tri)//10:].sum()/tri.sum()))
print('by new triangles: frames, graphics work, geometry pass, builds (ms)')
for lo,hi in((0,1),(1,1e4),(1e4,3e4),(3e4,6e4),(6e4,1e5),(1e5,2e5),(2e5,1e9)):
    s=(tri>=lo)&(tri<hi)
    if s.sum()>5: print('  %7d.. %5d  %.2f  %.2f  %.2f   length %.2f, 98%% %.1f'%(lo,s.sum(),A[s,2].mean(),A[s,3].mean(),A[s,4].mean(),A[s,1].mean(),np.percentile(A[s,1],98)))
X=np.c_[np.ones(len(A)),tri/1e3,cnt,upd]; 
for n,y in(('builds',A[:,4]),('geometry pass',A[:,3]),('graphics work',A[:,2])): c=np.linalg.lstsq(X,y,rcond=None)[0]; print('%-14s = %.2f + %.4f ms per 1000 new triangles + %.4f per new structure + %.4f per updated one'%(n,*c))
# what even building would give: the same triangles with at most B a frame, the rest later
c=np.linalg.lstsq(X,A[:,2],rcond=None)[0]; w=A[:,2]
for B in (3e4,5e4,8e4):
    q=0;wait=[];o=[]
    for t in tri: q+=t; d=min(q,B); o.append(d); q-=d; wait.append(q/B)
    nw=w+(np.array(o)-tri)/1e3*c[1]; print('at most %d a frame: work 98%% %.1f -> %.1f, 99.5%% %.1f -> %.1f; a structure waits up to %.1f frames, 99%% %.1f'%(B,*np.percentile(w,98,keepdims=True),*np.percentile(nw,98,keepdims=True),*np.percentile(w,99.5,keepdims=True),*np.percentile(nw,99.5,keepdims=True),max(wait),np.percentile(wait,99)))
print('--- against the frames around (same place)')
L=A[:,1]; W=A[:,2]; fn=A[:,0]; n=len(A); loc=np.array([np.median(L[max(0,i-8):i+9]) for i in range(n)]); lw=np.array([np.median(W[max(0,i-8):i+9]) for i in range(n)]); ex=L-loc; ew=W-lw
sm=np.array([np.median(tri[max(0,i-8):i+9]) for i in range(n)])
for lo,hi in((0,1e4),(1e4,3e4),(3e4,6e4),(6e4,1e5),(1e5,2e5),(2e5,1e9)):
    s=(tri>=lo)&(tri<hi); print('  %7d.. %5d frames: %+.2f ms longer, %+.2f ms more graphics work; next frame %+.2f; over 3 ms longer: %.1f%%'%(lo,s.sum(),ex[s].mean(),ew[s].mean(),ex[np.minimum(np.where(s)[0]+1,n-1)].mean(),100*(ex[s]>3).mean()))
k=np.argsort(-L)[:n//100]; print('slowest 1%%: %.1f ms; with over 60,000 new triangles in it: %.0f%% (all frames %.0f%%); in it or the one before: %.0f%% (all %.0f%%)'%(L[k].mean(),100*(tri[k]>6e4).mean(),100*(tri>6e4).mean(),100*(np.maximum(tri[k],tri[np.maximum(k-1,0)])>6e4).mean(),100*(np.maximum(tri[1:],tri[:-1])>6e4).mean()))
f=np.linalg.lstsq(np.c_[np.ones(n),tri/1e3,cnt],ex,rcond=None)[0]; print('longer than around = %.2f + %.4f per 1000 triangles + %.4f per structure'%tuple(f))
def low(x): q=np.sort(x); return 1000/q[-(len(q)//100):].mean()
flat=L-(f[1]*(tri-sm)/1e3+f[2]*(cnt-np.array([np.median(cnt[max(0,i-8):i+9]) for i in range(n)]))); print('1%% low now %.1f fps; were all builds as even as the frames around: %.1f fps, average %.2f -> %.2f'%(low(L),low(flat),1000/L.mean(),1000/flat.mean()))
