"""GPU power beside fps (12/25): median package W, 3D queue, clock and joules a frame while driving. usage: gpu_power.py <label start> [...]   (run anywhere)"""
import csv,sys,glob,re,statistics as S,os
B='@WORK@/GTA6/PrivateBuildV6/logs/'
for t in sys.argv[1:]:
    for p in sorted(glob.glob(B+'ohm-%s*.csv'%t),key=os.path.getmtime):
        n=os.path.basename(p)[4:-4]
        with open(p,encoding='utf-8-sig',errors='replace') as f: R=list(csv.reader(f))
        if len(R)<8: continue
        h=R[0]; col=lambda w: next((i for i,x in enumerate(h) if w in x),None); rows=R[1+len(R)//3:-3]
        def med(i):
            v=[]
            for r in rows:
                try: v.append(float(r[i]))
                except Exception: pass
            return S.median(v) if v else 0
        w,q,c,cpu=[med(col(x)) if col(x) is not None else 0 for x in ('GPU Package|Power','D3D 3D|','GPU Core|Clock','CPU Package|Power')]
        fps=0; q2=B+'pm-%s.csv'%n
        if os.path.exists(q2):
            with open(q2,encoding='utf-8-sig',errors='replace') as f:
                rr=csv.reader(f); hh=next(rr); k=next((i for i,x in enumerate(hh) if x.lower() in('msbetweenpresents','frametime','ms_between_presents')),None)
                if k is not None:
                    v=[]
                    for r in rr:
                        try: v.append(float(r[k]))
                        except Exception: pass
                    v=v[len(v)//3:-60]; fps=1000*len(v)/sum(v) if v else 0
        print('%-22s GPU %3.0f W  3D %3.0f%%  %4.0f MHz  CPU %3.0f W  presents/s %5.1f%s'%(n,w,q,c,cpu,fps,'  %.2f J each'%(w/fps) if fps else ''))
