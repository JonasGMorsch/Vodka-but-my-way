"""Black bars above and below in pictures of a run (12/30; without the left quarter, where the performance panel covers them). usage: py -3.11 bars_find.py <folder> [...]"""
import sys,glob,os
from PIL import Image
import numpy as np
from concurrent.futures import ThreadPoolExecutor
def one(f):
    a=np.asarray(Image.open(f).convert('L').resize((480,270)))[:,120:]; d=(np.percentile(a,97,axis=1)<10)
    t=next((i for i in range(135) if not d[i]),135); b=next((i for i in range(135) if not d[269-i]),135); return os.path.basename(f),t/2.7,b/2.7,float(a.mean())
for d in sys.argv[1:]:
    F=sorted(sum((glob.glob(d+'/*.'+x) for x in('png','jpg','bmp')),[]))
    with ThreadPoolExecutor(6) as p: R=list(p.map(one,F))
    H=[r for r in R if 1.5<r[1]<30 and 1.5<r[2]<30 and r[3]>4]; print('==',d,len(F),'pictures, with bars above and below:',len(H))
    for r in H[:14]: print('   %s  above %.0f%%, below %.0f%% of the height'%r[:3])
