"""12/27: what a draw's time goes with (triangles, groups, pixels), by pass, from a listing with TICKS: least squares without negative shares; then what the dearest pixel programs cost a pixel. usage: draw_fit.py <list.txt>"""
import re,sys,collections as C,numpy as np
D=[]
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    q=re.search(r'COUNTS vertices (\d+) groups (\d+) triangles (\d+) clipped (\d+) pixels (\d+) TICKS (\d+)',l); m=re.search(r' TO \[([^\]]*)\]',l)
    if q and m: v=list(map(int,q.groups())); D.append((m[1].count(':Target'),*v[:5],v[5]/100,(re.search(r'\bps=(\w+)',l) or [0,'-'])[1],(re.search(r'\bms=(\w+)',l) or [0,'-'])[1]))
base=np.median([d[6] for d in D if d[2]==0 and d[3]==0])
for n,sel in (('6 targets',lambda d:d[0]>=5),('1-3 targets',lambda d:0<d[0]<5),('depth',lambda d:d[0]==0)):
    S=[d for d in D if sel(d) and (d[2] or d[3])]; A=np.array([[1,d[3]-d[4],d[4],d[5]] for d in S],float); y=np.array([max(d[6]-base,0) for d in S]); x=np.zeros(4); s=A.max(0); s[s==0]=1; B=A/s; act=list(range(4))
    while act:
        c=np.linalg.lstsq(B[:,act],y,rcond=None)[0]
        if (c>=0).all(): x[act]=c; break
        act.pop(int(np.argmin(c)))
    p=x/s; t=y.sum(); part=A.sum(0)*p
    print(f'{n}: {len(S)} draws {t/1e3:.2f} ms alone | each draw {p[0]:.2f} us = {part[0]/1e3:.2f} ms | triangles thrown away {p[1]*1e3:.3f} ns = {part[1]/1e3:.2f} | triangles kept {p[2]*1e3:.3f} ns = {part[2]/1e3:.2f} | pixels {p[3]*1e3:.3f} ns = {part[3]/1e3:.2f} | totals tri {A[:,1:3].sum()/1e6:.2f}M kept {A[:,2].sum()/1e6:.2f}M px {A[:,3].sum()/1e6:.2f}M')
    P=C.defaultdict(lambda:[0,0,0,0.])
    for d,yy in zip(S,y): q=P[d[7]]; q[0]+=1; q[1]+=d[3]; q[2]+=d[5]; q[3]+=yy
    for k,q in sorted(P.items(),key=lambda x:-x[1][3])[:10]: print(f'   {k} {q[3]/1e3:.3f} ms {q[0]} draws {q[1]/1e3:.0f}k tri {q[2]/1e3:.0f}k px  {q[3]*1e3/max(q[2],1):.2f} ns/px {q[3]*1e3/max(q[1],1):.2f} ns/tri')
