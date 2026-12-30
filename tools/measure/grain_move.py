"""Grain in pictures without losses while the camera moves (12/30): what is finer than 5 pixels, in the places that are smooth when seen from afar. usage: py -3.11 grain_move.py <folder> [set ...]   <folder>/<set>/sNNN-K.png; pictures of one set are laid beside the nearest ones of the first set."""
import sys,glob,os
from PIL import Image,ImageFilter
import numpy as np
from concurrent.futures import ProcessPoolExecutor
def one(f):
    im=Image.open(f).convert('L'); a=np.asarray(im,dtype=np.float32); m=np.asarray(im.filter(ImageFilter.MedianFilter(5)),dtype=np.float32); r=np.abs(a-m)
    h,w=a.shape; H,W=h//24,w//24; B=lambda x:x[:H*24,:W*24].reshape(H,24,W,24)
    mean=B(a).mean(axis=(1,3)); low=np.asarray(im.resize((w//6,h//6),Image.BOX),dtype=np.float32)[:H*4,:W*4].reshape(H,4,W,4); flat=low.std(axis=(1,3))<2.0; lit=(mean>25)&(mean<235); n=B(r).mean(axis=(1,3))
    q=np.asarray(im.resize((96,54),Image.BOX),dtype=np.float32); z=flat&lit
    return f,(float(n[z].mean()) if z.sum()>40 else None),float(np.percentile(n[z],90)) if z.sum()>40 else None,float(z.mean()),q
if __name__=='__main__':
    D=sys.argv[1]; S=sys.argv[2:] or sorted(os.listdir(D)); V={}
    with ProcessPoolExecutor(30) as p: R=list(p.map(one,[f for s in S for f in sorted(glob.glob(f'{D}/{s}/*.png'))],chunksize=4))
    for f,*v in R: V.setdefault(os.path.basename(os.path.dirname(f)),[]).append((os.path.basename(f)[:-4],*v))
    for s in S: v=[x for x in V[s] if x[1] is not None]; print('%-6s %3d pictures; fine unrest where it is smooth: %.3f of 255 (worst tenth %.3f)'%(s,len(v),np.mean([x[1] for x in v]),np.mean([x[2] for x in v])))
    for s in S[1:]:
        P=[]
        for x in V[s]:
            if x[1] is None: continue
            e,b=min(((np.abs(x[4]-y[4]).mean(),y) for y in V[S[0]] if y[1] is not None),key=lambda t:t[0])
            if e<4: P.append((b,x,e))
        if P: d=[x[1]/b[1] for b,x,e in P]; print('%s against %s, %d pairs of the same view: %.3f -> %.3f, ratio %.3f (middle; from %.2f to %.2f)'%(s,S[0],len(P),np.mean([b[1] for b,x,e in P]),np.mean([x[1] for b,x,e in P]),np.median(d),np.percentile(d,10),np.percentile(d,90))); print('   nearest:',' '.join('%s~%s(%.1f)'%(x[0],b[0],e) for b,x,e in sorted(P,key=lambda t:t[2])[:6]))
