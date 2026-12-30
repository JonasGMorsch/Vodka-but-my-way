"""12/27: one frame after the other as lines of packets: main queue against the queue of the structures' builds (and any other that ends its waits). usage: frame_line.py <dxg.gz> [frames=6] [from frame=100]"""
import sys,io,contextlib
src=open('gap_whose.py',encoding='utf-8').read().split("E=sorted(")[0]; n=int(sys.argv[2]) if len(sys.argv)>2 else 6; f0=int(sys.argv[3]) if len(sys.argv)>3 else 100; exec(src)
import collections as C
small=[c for c in iv if c!=m]; P=sorted(pres)[::2]
def name(c): return c[-8:]
for i in range(f0,f0+n):
    a,b=P[i],P[i+1]; print('--- frame %d: %.1f ms'%(i,(b-a)/1e3)); R=[]
    for c in iv:
        for s,e,q,th in iv[c]:
            if a<=s<b and (c==m or e-s>300): R.append((s,'MAIN ' if c==m else '   '+name(c),e,q))
    end=None
    for s,w,e,q in sorted(R):
        g=''
        if w=='MAIN ':
            if end and s-end>60: g='  <<< stood %.2f'%((s-end)/1e3)
            end=max(end or e,e)
        print('%6.2f .. %6.2f  %-12s ran %5.2f  handed in %6.2f%s'%((s-a)/1e3,(e-a)/1e3,w,(e-s)/1e3,((q or s)-a)/1e3,g))
