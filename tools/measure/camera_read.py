"""Does the camera move evenly for the eye? (12/30) usage: py -3.11 -I camera_read.py <ticks file> [...]   From LARP_PC_TICKS_FILE: how far the camera went from picture to picture, over the
time the picture before it was seen. A route of even speed gives even numbers; what is uneven here is seen as stutter, whatever the graph of frames says."""
import sys,math,statistics as S,bisect
q=lambda v,p:sorted(v)[min(len(v)-1,int(p*len(v)))]
def read(f):
    T=[];C=[];G=[]
    for l in open(f):
        c=l.strip().split(',')
        try:
            if c[0]=='c' and len(c)==14: C.append((int(c[1])/1e4,)+tuple(float(x) for x in c[2:]))
            elif c[0]=='s' and len(c)==3: G.append((int(c[1])/1e4,int(c[2])/1e3))
            elif len(c)==2: T.append((int(c[0])/1e4,int(c[1])/1e4))
        except ValueError: pass
    return T,C,G
def turn(a,b):
    # (Not by the arc cosine of the rows' product: rounded to five places that says 0.3 degrees where nothing moved. 12/30, found by the camera that stood still.)
    d=math.sqrt(sum((a[4+k]-b[4+k])**2 for k in range(9))/2); return math.degrees(2*math.asin(min(1,d/2)))
for f in sys.argv[1:]:
    T,C,G=read(f); n=f.replace('\\','/').split('/')[-1]
    if not C: print(n,'no camera'); continue
    t=[c[0] for c in C]; J=[bisect.bisect_right(t,s)-1-i for i,(_,s) in enumerate(T)]; print('==',n,'pictures',len(T),'cameras',len(C),'steps',len(G))
    best=None
    for back in range(0,4):
        V=[];W=[];D=[]
        for i in range(401,len(T)-1):
            j=bisect.bisect_right(t,T[i][1])-1-back
            if j<1: continue
            a,b=C[j-1],C[j]; ms=T[i][1]-T[i-1][1]; own=b[0]-a[0]
            d=math.dist(a[1:4],b[1:4]); w=turn(a,b)
            if d>3 or ms>250: continue
            V.append(d/ms*1000); W.append(w/ms*1000); D.append((T[i][1],ms,d,w,own))
        def uneven(v):
            m=[S.median(v[max(0,i-15):i+16]) for i in range(len(v))]; e=[abs(x/y-1)*100 for x,y in zip(v,m) if y>1e-3]; return (S.mean(e),q(e,.5),q(e,.9),100*sum(x>25 for x in e)/len(e)) if len(e)>50 else None
        r=(uneven(V),uneven(W)); 
        if r[1] and (best is None or r[1][0]<best[1][1][0]): best=(back,r,D,V,W)
    if not best: print('   the camera does not move'); continue
    back,r,D,V,W=best
    for name,x,v in(('goes',r[0],V),('turns',r[1],W)):
        if x: print('   camera %s: %.1f a second in the middle; off its own even speed by %.1f%% on average, half over %.1f%%, one in ten over %.0f%%; %.1f%% of the pictures over a quarter off'%(name,S.median(v),*x))
    k=len(D)//2; print('   a stretch (picture ms / turned, thousandths of a degree / between cameras ms):',' '.join('%.0f/%.0f/%.0f'%(d[1],d[3]*1000,d[4]) for d in D[k:k+16]))
    same=sum(d[2]<1e-4 and d[3]<2e-3 for d in D); print('   pictures with the very same camera as the one before: %d of %d'%(same,len(D)))
