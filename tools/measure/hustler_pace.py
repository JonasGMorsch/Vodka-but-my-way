"""Numbers of a Hustler drive (run\\drive.ps1), worked out as pace.py does for V7. usage: py -3.11 -I hustler_pace.py <name> [...]"""
import csv,sys,re,glob,ctypes as C,time,datetime as D
O='@WORK@/runners/hustler/run/own/'
q=C.c_uint64(); C.windll.kernel32.QueryPerformanceCounter(C.byref(q)); NOWQ,NOWT=q.value,time.time()
def pct(v,p): v=sorted(v); return v[min(len(v)-1,int(len(v)*p))]
print('%-22s| fps   1%%   0.1%% | p50   p95   p99   max  | <30%%  >50ms | CPU ms/fr  CPU W load%% | GPU W load%% | busiest'%'drive')
for name in sys.argv[1:]:
    log=re.sub(r'\x1b\[[0-9;]*m','',open(O+'logs/%s.log.err'%name,encoding='utf-8',errors='replace').read())
    for m in re.finditer(r'(\S+Z)\s+INFO \S*: scene: measured (\S+): (.*)',log):
        end=D.datetime.fromisoformat(m[1].replace('Z','+00:00')).timestamp()
        g=[float(x) for x in open(O+'shots/%s/%s-frames.csv'%(name,m[2])).read().split()[1:]]
        z=end; a=z-sum(g)/1000; s=sorted(g)[::-1]; low=lambda p:1000/(sum(s[:max(1,int(len(s)*p))])/max(1,int(len(s)*p)))
        R=list(csv.reader(open(O+'logs/ohm-%s.csv'%name,encoding='utf-8',errors='replace'))); h=R[0]; b=[x for x in R[1:] if len(x)==len(h) and a+2<=float(x[0])<=z+1]
        def col(p):
            i=[k for k,c in enumerate(h) if re.search(p,c)]; v=[float(x[i[0]]) for x in b if x[i[0]]] if i else []
            return sum(v)/len(v) if v else float('nan')
        qa,qz=[NOWQ-(NOWT-t)*1e7 for t in (a,z)]; rows=[];T=[]
        for l in open(O+'logs/cpu-%s.csv'%name,encoding='utf-8',errors='replace'):
            if l[0].isdigit(): rows.append([float(x) for x in l.split(',')])
            elif l[0]=='#': n,t,v=l[8:].rstrip().split(',')[-3:]; T.append((n or 'game',dict(tuple(map(int,x.split(':'))) for x in v.split(';') if x)))
        i=[k for k,x in enumerate(rows) if qa<=x[0]<=qz]; A,B=rows[i[0]],rows[i[-1]]; fr=len(g)*(B[0]-A[0])/(qz-qa)
        th=sorted(((v[i[-1]]-v[i[0]])/(B[1]-A[1])*(B[2]-A[2])/(B[0]-A[0])*100,n) for n,v in T if i[0] in v and i[-1] in v)[::-1][:6]
        print('%-22s| %4.1f %5.1f %5.1f | %4.1f %5.1f %5.1f %6.1f | %4.1f  %4d | %7.0f %8.0f %4.0f | %5.0f %4.0f | %s'%(name+' '+m[2],1000*len(g)/sum(g),low(.01),low(.001),pct(g,.5),pct(g,.95),pct(g,.99),s[0],100*sum(x for x in g if x>33.4)/sum(g),sum(x>50 for x in g),
            (B[2]-A[2])/1e4/fr,col(r'CPU Package\|Power'),col(r'CPU Total\|Load'),col(r'GPU (Package|Core)\|Power'),col(r'\|GPU Core\|Load'),', '.join('%s %.0f%%'%(n,x) for x,n in th)))
    if 'scene: lost' in log: print(name,'LOST:',re.search(r'scene: lost.*',log)[0][:300])
