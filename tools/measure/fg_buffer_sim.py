"""Offline (12/23): how even would 2x frame generation be if finished frames were released on a steady beat?
g = when each frame is ready (GPU done, shown at once today). Release s_k = clamp(s_(k-1)+T, g_k, g_k+B); T follows the frame time.
usage: py -3.11 -I fg_buffer_sim.py <run label> ..."""
import csv,sys
L='@WORK@/GTA6/PrivateBuildV6/'
runs={}
for l in open(L+'logs/ab-interleave.txt','rb').read().replace(b'\0',b'').decode('utf-8','replace').splitlines():
    p=l.split()
    if len(p)>2 and p[2].startswith('run='): runs[p[0].lstrip('\ufeff')]=p[2][4:]
q=lambda v,p:sorted(v)[min(len(v)-1,int(len(v)*p))]
def ready(lab):
    w=[int(r['qpc_ticks']) for r in csv.DictReader(open(L+'benchmarks/'+runs[lab]+'/frames.csv',encoding='utf-8'))]
    R=[r for r in csv.DictReader(open(L+'logs/pm-'+lab+'.csv',encoding='utf-8-sig')) if w[0]<=int(r['TimeInQPC'])<=w[-1] and r['MsUntilDisplayed'] not in ('NA','')]
    T=[int(r['TimeInQPC'])/1e4 for r in R]; D=[t+float(r['MsUntilDisplayed']) for t,r in zip(T,R)]
    return [D[i+1] for i in range(1,len(T)-2) if T[i+1]-T[i]<T[i]-T[i-1] and T[i+1]-T[i]<T[i+2]-T[i+1]]
def sim(g,B,win,lead=1.0):
    s=[g[0]]; iv=[]
    for k in range(1,len(g)):
        iv.append(g[k]-g[k-1]); w=iv[-win:]; T=lead*sum(w)/len(w)
        s.append(min(max(s[-1]+T,g[k]),g[k]+B) if B else g[k])
    pic=[]; near=late=0; n=0
    for k in range(win,len(s)-1):
        w=[g[j]-g[j-1] for j in range(k-win+1,k+1)]; h=sum(w)/len(w)/2
        a,b=h,s[k+1]-s[k]-h; n+=1; near+=abs(a-b)<4; late+=b>1.5*a; pic+=[a,b]
    d=[x-y for x,y in zip(s,g)]
    return 100*near/n,100*late/n,q(pic,.95),q(pic,.99),sum(d)/len(d)
G={l:ready(l) for l in sys.argv[1:]}
print('buffer ms, frames averaged | +-2ms%%  late%%  picture p95 p99 | mean added delay ms    (mean over %d runs)'%len(G))
for win in (8,16,32):
    for B in (0,4,8,12,16,20):
        r=[sim(g,B,win) for g in G.values()]; print('  %2d  %2d                | %4.0f  %5.1f   %5.1f %5.1f      | %4.1f'%(B,win,*[sum(x[i] for x in r)/len(r) for i in range(5)]))
