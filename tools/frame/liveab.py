"""A/B in the running test game by live switches, standing still. usage: liveab.py <seconds a turn> <rounds> "A lines" "B lines"   (lines: NAME=n,NAME=n; - for none)"""
import sys,time,glob,os,re,statistics as S
W='@WORK@/GTA6/PrivateBuildV8/cache/loop-fly/menu-live.txt'; L=max(glob.glob('@WORK@/GTA6/PrivateBuildV8/logs/v8-menu-*.log'),key=os.path.getmtime)
T,N=float(sys.argv[1]),int(sys.argv[2]); K=sys.argv[3:]; R={k:[] for k in K}
def lines():
    s=open(L,'rb').read()[-400000:].replace(b'\0',b'').decode('utf-8','replace'); return re.findall(r'T(\d\d):(\d\d):(\d\d)\.\d+Z.*?direct: ([\d.]+) fps, median ([\d.]+) ms, 95th ([\d.]+), 99th ([\d.]+), longest ([\d.]+)',s)
mk=[]
for r in range(N):
    for k in (K if r%2==0 else K[::-1]):
        open(W,'w').write('' if k=='-' else k.replace(',','\n')+'\n'); t=time.time(); time.sleep(T); mk.append((k,t,time.time()))
time.sleep(1); X=lines(); day=time.time()//86400*86400
for h,m,s,f,md,p95,p99,lo in X:
    t=day+int(h)*3600+int(m)*60+int(s)
    for k,a,b in mk:
        # a line tells of the 5 s before it: all of them inside the turn, behind its first second
        if a+6<=t+.99 and t<=b: R[k].append((float(f),float(md),float(p95),float(lo)))
for k in K:
    v=R[k]
    if v: print('%-44s %2d lines: fps %.2f  median %.2f ms  95th %.2f  longest %.0f  | %s'%(k,len(v),S.mean(x[0] for x in v),S.mean(x[1] for x in v),S.mean(x[2] for x in v),max(x[3] for x in v),' '.join('%.1f'%x[0] for x in v)))
open(W,'w').write('')
