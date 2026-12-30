"""12/29: as turns_read.py, by the frames alone (for flights without the card's marks, LARP_PC_RENDER_TIMES=0): ms a real frame, on against off, neighbours in time. Same boot as the flight.
usage: turns_frames.py <run> <live log> [pictures a real frame=2]"""
import sys,time,csv,datetime as D,statistics as S
off=min((time.time()-time.perf_counter() for _ in range(50)),key=lambda x:x); day=D.datetime.now(D.timezone.utc).replace(hour=0,minute=0,second=0,microsecond=0).timestamp()
sec=lambda s:(lambda h,m,x:int(h)*3600+int(m)*60+float(x))(*s.split(':')); k=float(sys.argv[3]) if len(sys.argv)>3 else 2
L=[(sec(a)+day,int(b)) for a,b in (l.split() for l in open(sys.argv[2]) if l.strip())]
F=[int(r['qpc_ticks'])/int(r['qpc_hz'])+off for r in csv.DictReader(open(sys.argv[1]+'/frames.csv'))]
W=[]
for (a,v),(b,_) in zip(L,L[1:]):
    x=[t for t in F if a+.6<t<b-.1]
    if len(x)>200 and x[0]<a+.8 and x[-1]>b-.3: W.append((v,1000*k*(x[-1]-x[0])/(len(x)-1)))
    else: W.append(None)
d=[]
for a,b,c in zip(W,W[1:],W[2:]):
    if a and b and c and a[0]==c[0]!=b[0] and abs(a[1]-c[1])<.8: d.append((1 if b[0]>a[0] else -1)*(b[1]-(a[1]+c[1])/2))
ok=[w[1] for w in W if w]; print(len(ok),'stretches, ms a frame: '+' '.join('%.2f'%x for x in ok[:40]))
if len(d)>2: print('%d triples: on against off %+.3f ms a frame (+-%.3f, median %+.3f)'%(len(d),S.mean(d),S.stdev(d)/len(d)**.5,S.median(d)))
