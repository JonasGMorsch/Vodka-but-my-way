"""12/27: where along the lap the card runs dry for the processor's list. Frames of the file of single frames are put on the laps by adding up their lengths against frames.csv.
usage: late_where.py <file of single frames> <run folder>"""
import sys,csv,re,collections as C,numpy as np
F=[];W=C.defaultdict(list)
for l in open(sys.argv[1],errors='replace'):
    p=l.split()
    if l[0]=='W' and len(p)>=9: W[int(p[1])].append((float(p[2]),float(p[5]),p[6],p[7],p[8]))
    elif l[0]=='F': F.append((int(p[1]),float(p[2])))
pres=[(float(r['elapsed_seconds']),float(r['frametime_ms'] or 0),r['pass']) for r in csv.DictReader(open(sys.argv[2]+'/frames.csv'))]
laps=C.OrderedDict()
for t,ms,k in pres: laps.setdefault(k,[]).append((t,ms))
num=np.array([f[0] for f in F]); ln=np.array([f[1] for f in F]); at=np.cumsum(ln)/1e3
for k,v in laps.items():
    a=np.array(v); real=(a[:len(a)//2*2,1].reshape(-1,2).sum(1)); n=len(real)
    # the best place for this row of real frames in the row of the card's frames
    best=min(range(0,len(ln)-n),key=lambda i:np.abs(np.convolve(ln[i:i+n]-real,np.ones(5)/5,'valid')).sum()) if len(ln)>n else 0
    t=np.cumsum(ln[best:best+n])/1e3; late=[(t[i],w[0],float(w[3])) for i in range(n) for w in W[num[best+i]] if w[0]>1.5 and w[3]!='?' and float(w[3])>.6*w[0]]; other=[(t[i],w[0]) for i in range(n) for w in W[num[best+i]] if w[0]>1.5 and w[3]!='?' and float(w[3])<=0]
    print('lap',k,'frames',num[best],'to',num[best+n-1],'%d late lists, %.0f ms; %d other pauses, %.0f ms'%(len(late),sum(x[1] for x in late),len(other),sum(x[1] for x in other)))
    print('   late at (s):',' '.join('%.1f(%.0f)'%(x[0],x[1]) for x in late)[:700]); print('   others at:',' '.join('%.1f(%.0f)'%x for x in other)[:300])
