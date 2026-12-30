"""12/26: which saved pictures have the black/white column streaks. streak_scan.py <folder>...  (columns: columns of 100+ pure black/white pixels ending within the picture)"""
import sys,glob,os; from PIL import Image; import numpy as np
for d in sys.argv[1:]:
    for n in sorted(sum((glob.glob(d+'/**/*.'+e,recursive=True) for e in('jpg','png','webp','bmp')),[])):
        try: a=np.asarray(Image.open(n).convert('L')).astype(int)
        except Exception as e: print(n,e); continue
        H,W=a.shape; k=max(1,H//1080); c={}
        for nm,m in(('black',a<=2),('white',a>=253)):
            t=0
            for x in range(0,W,k):
                q=np.flatnonzero(np.diff(np.r_[0,m[:,x].astype(int),0])); t+=sum(1 for s,e in zip(q[::2],q[1::2]) if 50*k<=e-s<=150*k)
            c[nm]=t
        print('%5d %5d  %dx%d  %s  %s'%(c['black'],c['white'],W,H,__import__('time').strftime('%d %H:%M',__import__('time').localtime(os.path.getmtime(n))),os.path.relpath(n,'.')))
