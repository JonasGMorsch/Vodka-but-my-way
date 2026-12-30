"""How much a standing picture changes from one picture to the next (12/30): grain and flicker. usage: py -3.11 grain_read.py <folder> <folder>   Bursts sNNN-K.jpg from shots-window.ps1; only bursts in which the camera stands; the performance panel (left quarter) is left out."""
import sys,glob,os,re
from PIL import Image
import numpy as np
from concurrent.futures import ThreadPoolExecutor
def burst(a):
    k,F=a; P=[np.asarray(Image.open(f).convert('L').resize((1280,720),Image.BOX),dtype=np.float32)[60:-60,340:] for f in F]
    big=[np.abs(x-y).mean() for x,y in zip(P,P[1:])]
    if max(big)>12 or P[0].mean()<6: return k,None
    S=np.stack(P); d=np.abs(np.diff(S,axis=0)); med=np.median(d,axis=0)      # (what passes by once, such as a car, is not grain: the middle of the changes is taken)
    return k,(float(med.mean()),float((med>4).mean()*100),float(S.mean()))
R={}
for d in sys.argv[1:3]:
    G={}
    for f in sorted(glob.glob(d+'/s*-*.jpg')): G.setdefault(os.path.basename(f)[:4],[]).append(f)
    with ThreadPoolExecutor(12) as p: R[d]={k:v for k,v in p.map(burst,[g for g in G.items() if len(g[1])>=5]) if v}
    v=list(R[d].values()); print('%s: %d bursts; change from picture to picture %.3f of 255 (middle over the picture), %.2f%% of it change by more than 4; brightness %.1f'%(os.path.basename(d),len(v),*(np.mean([x[i] for x in v]) for i in range(3))) if v else d+': none')
a,b=(R[d] for d in sys.argv[1:3])
for k in sorted(set(a)&set(b)): print('  %s: %.3f -> %.3f | %.2f%% -> %.2f%%'%(k,a[k][0],b[k][0],a[k][1],b[k][1]))
