"""12/27: pauses between neighbouring lists of the graphics queue: within one hand-over and between two, by whether the later was handed over in time. usage: batch_gaps.py <frames file>"""
import sys,collections as C,numpy as np
L=[]
for l in open(sys.argv[1],errors='replace'):
    if l[0]=='L':
        p=l.split()
        if p[2]=='0': L.append((float(p[6]),float(p[7]),float(p[5]),int(p[1]),float(p[4])))
L.sort(); G=C.defaultdict(list); fr=len({x[3] for x in L}); end=0
for a,b in zip(L,L[1:]):
    end=max(end,a[1]); g=(b[0]-end)/1e3
    if g>5000: continue
    G['one hand-over' if a[2]==b[2] else ('another, in time' if b[2]<end-50e0 else 'another, late')].append(g)
print(fr,'frames,',len(L)/fr,'lists each')
for k,v in G.items():
    v=np.array(v); print('%-18s %.1f a frame, median %.4f ms, p90 %.3f, sum %.3f ms a frame; over 0.05 ms: %.2f a frame, %.3f ms'%(k,len(v)/fr,np.median(v),np.percentile(v,90),v.clip(0).sum()/fr,(v>.05).sum()/fr,v[v>.05].sum()/fr))
