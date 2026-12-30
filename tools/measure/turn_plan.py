"""The plan of a turn of the title's main thread, from LARP_JOB_LOG (12/27): when it waits, what it hands out itself, when each kind of job runs (middle over the turns, ms from the
turn's begin). A batch that is handed out right behind a wait and does not need it could go out before it. usage: turn_plan.py <jobs.bin> [least job ms a turn=0.15]"""
import sys,io,contextlib,bisect,statistics as S
src=open(__file__.replace('turn_plan.py','job_path.py'),encoding='utf-8').read(); path=sys.argv[1]; least=float(sys.argv[2]) if len(sys.argv)>2 else .15
sys.argv=['x',path]; g={'__file__':__file__}
with contextlib.redirect_stdout(io.StringIO()): exec(src,g)
R,P,W,hz,main,base,nm,rva,Co=[g[k] for k in('R','P','W','hz','main','base','nm','rva','Co')]; ms=1e3/hz
wm=W[W[:,6]==main]; wm=wm[wm[:,0].argsort()]; first='6c539a'
b=[int(r[1]) for r in wm if rva(int(r[3]))==first]   # a turn: from the end of the last big wait to the next
T=list(zip(b,b[1:])); print(len(T),'turns, middle %.2f ms'%S.median((y-x)*ms for x,y in T))
rows=[]
def turn(t): i=bisect.bisect_right(b,t)-1; return i if 0<=i<len(T) else None
ws=Co.defaultdict(list)
for r in wm:
    i=turn(int(r[0])+1)
    if i is not None: ws[rva(int(r[3]))].append(((int(r[0])-b[i])*ms,(int(r[1])-b[i])*ms))
for k,v in ws.items():
    if len(v)>len(T)*.3 and S.median(y-x for x,y in v)>.03: rows.append((S.median(x for x,y in v),'WAIT  until %6.2f  (%.2f ms) at %s'%(S.median(y for x,y in v),S.median(y-x for x,y in v),k)))
# put by the main thread
name={}
for r in R: name.setdefault((int(r[2])),[]).append((int(r[0]),nm(r)))
for v in name.values(): v.sort()
ps=Co.defaultdict(list)
for r in P[P[:,6]==main]:
    i=turn(int(r[0])); q=name.get(int(r[2]))
    if i is None or not q: continue
    z=bisect.bisect_left(q,(int(r[0]),''))
    if z<len(q) and (q[z][0]-int(r[0]))*ms<20: ps[(i,q[z][1])].append((int(r[0])-b[i])*ms)
by=Co.defaultdict(list)
for (i,k),v in ps.items(): by[k].append((min(v),len(v)))
for k,v in by.items():
    if len(v)>len(T)*.3: rows.append((S.median(x for x,_ in v),'  puts %s x%d'%(k,S.median(c for _,c in v))))
js=Co.defaultdict(lambda:Co.defaultdict(list))
for r in R:
    i=turn(int(r[0]))
    if i is not None: js[nm(r)][i].append(((int(r[0])-b[i])*ms,(int(r[1])-b[i])*ms))
for k,d in js.items():
    if len(d)<len(T)*.3: continue
    tot=sum(y-x for v in d.values() for x,y in v)/len(T)
    if tot<least: continue
    a=S.median(min(x for x,_ in v) for v in d.values()); z=S.median(max(y for _,y in v) for v in d.values()); rows.append((a,'        job  %6.2f .. %6.2f  %5.2f ms of work, %3d runs, longest %.2f  %s'%(a,z,tot,S.median(len(v) for v in d.values()),S.median(max(y-x for x,y in v) for v in d.values()),k)))
for a,l in sorted(rows): print('%6.2f %s'%(a,l))
# how many threads are in a job along the turn (a job inside a job counts once), and which take most then
if len(sys.argv)>1:
    n=60; L=S.median((y-x)*ms for x,y in T); busy=[0.0]*n; who=[Co.Counter() for _ in range(n)]
    for t in set(R[:,6]):
        x=byT_[int(t)] if 'byT_' in globals() else g['byT'][int(t)][1]; open_=0
        for r in x:
            s,e=int(r[0]),int(r[1]); a=max(s,open_); 
            i=turn(s)
            if i is None: continue
            u,v=T[i]; k=(v-u)
            f=lambda q:min(n-1e-9,max(0,(q-u)/k*n))
            p,q=f(a),f(e); z=int(p)
            who_k=nm(r)
            pp,qq=f(s),f(e); zz=int(pp)
            while pp<qq: d=min(qq,zz+1)-pp; who[zz][who_k]+=d; pp+=d; zz+=1
            while p<q: d=min(q,z+1)-p; busy[z]+=d; p+=d; z+=1
            open_=max(open_,e)
    print('\nalong the turn (each line %.2f ms): threads in jobs, and the jobs (threads each)'%(L/n))
    for i in range(n): print('%6.2f %5.1f %s  %s'%(i*L/n,busy[i]/len(T),('#'*int(round(busy[i]/len(T)))).ljust(14),', '.join('%s %.1f'%(a,b/len(T)) for a,b in who[i].most_common(5))))
