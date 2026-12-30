"""Which traces hold a frame over N ms (12/26). usage: find_stalls.py [ms]"""
import pickle,glob,os,re,sys
from datetime import datetime,timezone
from concurrent.futures import ProcessPoolExecutor
lim=float(sys.argv[1]) if len(sys.argv)>1 else 80
def one(p):
    D=pickle.load(open(p,'rb')); 
    if 't0' not in D: return p,None,None
    cs=D['cs']; return p,D['t0']/1000+min(c[0] for c in cs)/1e6,D['t0']/1000+max(c[0] for c in cs)/1e6
if __name__=='__main__':
    H=[]
    for l in sorted(glob.glob('@WORK@/GTA6/PrivateBuildV6/benchmarks/202612*/victory.log')):
        if os.path.getmtime(l)<1.7e9 : continue
        for s in open(l,encoding='utf-8',errors='replace'):
            if 'hitch: frame interval' in s:
                d=float(re.search(r'dt_ms=([\d.]+)',s)[1])
                if lim<d<800: H.append((datetime.strptime(s[:26],'%Y-%m-%dT%H:%M:%S.%f').replace(tzinfo=timezone.utc).timestamp(),d,re.search(r'present_ms=([\d.]+) .*prep_ms=([\d.]+)',s).groups(),re.search(r'draws=(\d+)',s)[1],l.split('/')[-2].split('\\')[-1]))
    P=sorted(glob.glob('@WORK@/victory-cache/xperf/*.pkl'),key=os.path.getmtime)[-40:]
    with ProcessPoolExecutor(6) as x:
        for p,a,b in x.map(one,P):
            if a is None: print(os.path.basename(p),'has no clock'); continue
            print(os.path.basename(p),'%.0f s'%(b-a),[h[1:] for h in H if a<h[0]<b])
