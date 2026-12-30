"""12/29: standing pictures of two runs, traffic taken out by the median of several shots. usage: pics_cmp.py <old dir> <new dir> <out.jpg>"""
import sys,glob,numpy as np
from PIL import Image
load=lambda p:np.asarray(Image.open(p).convert('RGB'))
def places(d):
    P=[]
    for f in sorted(glob.glob(d+'/*.jpg')):
        a=load(f); s=np.asarray(Image.fromarray(a[:, 700:]).resize((64,36))).astype(float)
        if s.mean()<20: continue
        for q in P:
            if abs(q[0]-s).mean()<6: q[1].append(a); break
        else: P.append((s,[a]))
    return [q for q in P if len(q[1])>=3]
A,B=places(sys.argv[1]),places(sys.argv[2]); out=[]
for s,a in A:
    m=[b for t,b in B if abs(t-s).mean()<8]
    if not m or (s[:4].mean()>0 and len(a)<3): continue
    b=m[0]; k=min(len(a),len(b),7); a,b=a[-k:],b[-k:]
    ma,mb=(np.median(np.stack(x),0).astype(np.int16) for x in(a,b)); h=len(a)//2
    d=abs(ma-mb).max(2); own=abs(np.median(np.stack(a[:h+1]),0)-np.median(np.stack(a[h:]),0)).max(2); d[:,:700]=0; own[:,:700]=0
    print('place with %d and %d shots: mean difference %.2f of 255, over 40: %.3f%%; the old against itself: %.2f, %.3f%%'%(len(a),len(b),d.mean(),100*(d>40).mean(),own.mean(),100*(own>40).mean()))
    # blocks of 60 with the most difference
    H,W=d.shape; blk=d[:H//60*60,:W//60*60].reshape(H//60,60,W//60,60).mean((1,3)); w=np.dstack(np.unravel_index(np.argsort(-blk.ravel())[:5],blk.shape))[0]; print('  most at',[(int(x*60),int(y*60),round(float(blk[y,x]),1)) for y,x in w])
    out.append(np.vstack([ma,mb,np.repeat(np.clip(d*4,0,255)[...,None],3,2)]))
if out: Image.fromarray(np.hstack(out).astype(np.uint8)).resize((len(out)*1200,3*675)).save(sys.argv[3],quality=88)
