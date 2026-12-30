"""12/27: what is different in the slow frames of a trace, by the card's queues. Real frames, cut at the ray structures' builds. usage: slow_frames.py <dxg.gz>"""
import sys,bisect,statistics as S
src=open('gap_whose.py',encoding='utf-8').read().split("E=sorted(")[0]; exec(src)
def union(v):
    o=[]
    for s,e,*_ in v:
        if o and s<=o[-1][1]: o[-1][1]=max(o[-1][1],e)
        else: o.append([s,e])
    return o
U={c:union(v) for c,v in iv.items()}
def busy(c,a,b): return sum(max(0,min(e,b)-max(s,a)) for s,e in U[c] if e>a and s<b)/1e3
# (Two presents a real frame with frame generation: cut at the builds' queue, which works once a frame: 1 to 3 packets, more than 0.8 ms in all.)
F=len(pres)/2; ray=min((c for c in iv if c!=m and 0.5<len(iv[c])/F<3.2 and tot[c]/1e3/F>1.5),key=lambda c:tot[c]); P=[]
for s,e,*_ in iv[ray]:
    if e-s>300 and (not P or s-P[-1]>12000): P.append(s)
R=[]; print('cut at queue %s'%ray[-8:])
for a,b in zip(P,P[1:]):
    d=(b-a)/1e3
    if d<100: R.append((d,a,{c:busy(c,a,b) for c in U}))
R.sort(key=lambda r:r[0]); n=len(R); mid=R[n//4:3*n//4]; slow=R[-max(8,n//20):]
print('%d frames, median %.1f ms, slowest twentieth from %.1f to %.1f ms'%(n,S.median(r[0] for r in R),slow[0][0],slow[-1][0]))
A=lambda g,c:S.mean(r[2][c] for r in g)
print('main queue: usual %.1f ms work, slow %.1f; standing usual %.2f, slow %.2f'%(A(mid,m),A(slow,m),S.mean(r[0]-r[2][m] for r in mid),S.mean(r[0]-r[2][m] for r in slow)))
for c in U:
    if c!=m: print('  %s: usual %.2f, slow %.2f'%(c[-8:],A(mid,c),A(slow,c)))
t0=P[0]
print('when (s): '+' '.join('%.2f:%.0f/%.0f'%((r[1]-t0)/1e6,r[0],r[2][m]) for r in sorted(slow,key=lambda r:r[1])))
