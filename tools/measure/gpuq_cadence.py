"""Is uneven frame generation the pacer's or the frame times'? (12/23) usage: py -3.11 -I gpuq_cadence.py <dump>
G = picture presented by the app's thread (shown when the GPU finishes the frame), R = by XeSS-FG's presenter thread (timer)."""
import sys,collections
start=[];stop={}; name={}
for l in open(sys.argv[1],encoding='utf-8',errors='replace'):
    if 'PresentQueuePacket/' in l[:60] and 'larp' in l or 'PresentQueuePacket/win:Stop' in l[:70]:
        p=[x.strip() for x in l.split(',')]
        if not p[1].isdigit(): continue
        if 'Start' in p[0]: start.append((int(p[1]),int(p[3]),p[11]))
        else: stop[p[9]]=int(p[1])
    elif 'XeSS-FG Presenter' in l[:300] and l.lstrip().startswith(('T-Start','T-DCStart')):
        name['fg']=int(l.split(',')[3])
th=collections.Counter(t for _,t,_ in start); fg=name.get('fg') if name.get('fg') in th else 32868
E=sorted((stop[s],'R' if t==fg else 'G') for _,t,s in start if s in stop)
med=lambda v:sorted(v)[len(v)//2]; q=lambda v,p:sorted(v)[int(len(v)*p)]
rows=[]
for k in range(len(E)-3):
    if [x[1] for x in E[k:k+3]]==['G','R','G']:
        g0,r,g1=[x[0]/1e3 for x in E[k:k+3]]
        prev=next((E[j][0]/1e3 for j in range(k-1,-1,-1) if E[j][1]=='G'),None)
        if prev: rows.append((g0-prev,r-g0,g1-r,g1-g0))
print(len(rows),'pairs; order G->R share',len(rows)/max(1,len(E)//2))
for n,i in (('G to R (timer)',1),('R to next G',2),('G to G (real frame)',3)):
    v=[x[i] for x in rows]; print('%-22s p5 %.1f p25 %.1f p50 %.1f p75 %.1f p95 %.1f'%(n,*[q(v,p) for p in (.05,.25,.5,.75,.95)]))
def corr(a,b):
    ma,mb=sum(a)/len(a),sum(b)/len(b); s=lambda x,m:sum((y-m)**2 for y in x)**.5
    return sum((x-ma)*(y-mb) for x,y in zip(a,b))/(s(a,ma)*s(b,mb))
print('correlation of (R to next G) with this frame length %.2f; of (G to R) with half the previous frame %.2f'%(corr([x[2] for x in rows],[x[3] for x in rows]),corr([x[1] for x in rows],[x[0]/2 for x in rows])))
print('timer error vs half of previous frame: median %.2f ms'%med([abs(x[1]-x[0]/2) for x in rows]),' frame-to-frame change: median %.1f p90 %.1f ms'%(med([abs(x[3]-x[0]) for x in rows]),q([abs(x[3]-x[0]) for x in rows],.9)))
