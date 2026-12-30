"""12/26: the black and white streaks of a broken picture, in render pixels. streaks.py <picture>..."""
import sys; from PIL import Image; import numpy as np
for n in sys.argv[1:]:
    a=np.asarray(Image.open(n).convert('L')).astype(int); print(n,a.shape)
    for nm,m in(('black',a<=2),('white',a>=253)):
        runs=[]
        for x in range(0,m.shape[1],2):
            c=np.flatnonzero(np.diff(np.r_[0,m[:,x].astype(int),0])); runs+=[(x,s,e) for s,e in zip(c[::2],c[1::2]) if e-s>=100]
        out=[]
        for x,s,e in runs:
            o=next((o for o in out[::-1] if x-o[1]<=2 and abs(s-o[2])<=6 and abs(e-o[3])<=6),None)
            if o: o[1]=x
            else: out.append([x,x,s,e])
        print(' ',nm); [print('    x %g..%g (%g)  y %g..%g (%g)'%(o[0]/2,o[1]/2+1,(o[1]-o[0])/2+1,o[2]/2,o[3]/2,(o[3]-o[2])/2)) for o in out if o[1]-o[0]>=6][:0] or [print('    x %g..%g (%g)  y %g..%g (%g)'%(o[0]/2,o[1]/2+1,(o[1]-o[0])/2+1,o[2]/2,o[3]/2,(o[3]-o[2])/2)) for o in out if o[1]-o[0]>=6]
