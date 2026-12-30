"""12/27: how even drives are. jitter.py <tag>...  real = every second present of frames.csv (the game's own frames; generation 2x); shown = PresentMon, time between pictures on the screen."""
import sys,glob,os,csv,re,datetime as D,statistics as S,collections
V='@WORK@/GTA6/PrivateBuildV6/'; runs={}
for r in os.listdir(V+'benchmarks'):
    m=re.match(r'(\d{8}T\d{6})Z',r)
    if m: runs[D.datetime.strptime(m[1],'%Y%m%dT%H%M%S')-D.timedelta(hours=3)]=r
T=sorted(runs); G=collections.defaultdict(list)
low=lambda s,p:1000/S.mean(s[-max(1,round(len(s)*p)):])
def of(d):
    s=sorted(d); c=[abs(a-b) for a,b in zip(d,d[1:])]; m=S.median(d); return [1000/S.mean(d),low(s,.01),s[len(s)//2],s[int(len(s)*.99)],S.mean(c),100*sum(x>5 for x in c)/len(c),100*sum(x>1.5*m for x in d)/len(d)]
H='%5s %5s %6s %6s %6s %6s %7s'%('fps','1%','p50','p99','change','>5ms','>1.5x'); print('%-14s | real: %s | shown: %s'%('drive',H,H)); L=' '.join(['%5.1f','%5.1f','%6.1f','%6.1f','%6.2f','%5.1f%%','%6.2f%%'])
for tag in sys.argv[1:]:
    for f in sorted(glob.glob(V+'logs/bench-*-%s-*.log'%tag)):
        b=os.path.basename(f); t=D.datetime.strptime(b[6:21],'%Y%m%d-%H%M%S'); r=min(T,key=lambda x:abs((x-t).total_seconds())); lab=b[22:-4]; p=V+'logs/pm-'+lab+'.csv'
        if abs((r-t).total_seconds())>150 or not os.path.exists(V+'benchmarks/'+runs[r]+'/frames.csv'): print(b,'no run'); continue
        q=[int(x['qpc_ticks']) for x in csv.DictReader(open(V+'benchmarks/'+runs[r]+'/frames.csv',encoding='utf-8')) if x['phase']=='flight'][60:]
        if len(q)<600: print(b,'too short',len(q)); continue
        # the pairing with the steadier halves is the game's own beat
        real=min(([(b-a)/1e4 for a,b in zip(q[o::2],q[o+2::2])] for o in (0,1)),key=lambda d:S.mean(abs(a-b) for a,b in zip(d,d[1:]))); v=of(real); w=None
        if os.path.exists(p):
            R=csv.DictReader(open(p,encoding='utf-8-sig')); N=R.fieldnames; tc=next((c for c in N if 'QPC' in c.upper() or c in('CPUStartTime','TimeInQPC')),None); dc=next((c for c in N if 'DisplayChange' in c or c=='DisplayedTime'),None)
            if tc and dc:
                x=[float(a[dc]) for a in R if a[tc] not in('','NA') and q[0]<=float(a[tc])<=q[-1] and a[dc] not in('','NA','0','0.0000')]
                if len(x)>600: w=of(x)
        G[lab.split('-',2)[2]].append(v+(w or [float('nan')]*7)); print('%-14s | %s | %s'%(lab,L%tuple(v),L%tuple(w) if w else '-'))
print('means')
for k,g in G.items(): m=[S.mean(x) for x in zip(*g)]; print('%-14s | %s | %s  (%d)'%(k,L%tuple(m[:7]),L%tuple(m[7:]),len(g)))
