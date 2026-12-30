"""Where the late jobs of the chain sit (12/25): lateness by queue and priority, and whether those that went first had the same priority or a higher one.
usage: job_prio.py <jobs.bin> [...]"""
import sys,io,contextlib
src=open(__file__.replace('job_prio.py','job_order.py'),encoding='utf-8').read()
for path in sys.argv[1:]:
    sys.argv=['x',path]; g={'__file__':__file__.replace('job_prio.py','job_order.py')}
    with contextlib.redirect_stdout(io.StringIO()): exec(src,g)
    S,sf,q,pr,CH,us,bisect,Co,hz,turns=[g[k] for k in('S','sf','q','pr','CH','us','bisect','Co','hz','turns')]
    late=Co.Counter(); same=Co.Counter(); z=hz/1e3*turns
    for a,b,cur,k in CH:
        if b-a<us: continue
        cq=int(cur[5])>>8&255; cp=int(cur[5])>>16&255; i=bisect.bisect_right(sf,a); j=bisect.bisect_left(sf,b); m=[x for x in range(i,j) if q[x]==cq]
        if not m: continue
        d=(b-int(sf[m[0]]))/z; late[cq,cp]+=d
        for x in m: same[cq,cp,'higher' if pr[x]>cp else 'same' if pr[x]==cp else 'lower']+=d/len(m)
    jobs=Co.Counter(zip(q.tolist(),pr.tolist())); time=Co.Counter()
    for r,a,b in zip(S,q.tolist(),pr.tolist()): time[a,b]+=(int(r[1])-int(r[0]))/z
    print('\n'+path,'%d turns'%turns); print(' queue prio  jobs/turn  ms of work/turn  chain late ms/turn   behind higher / same / lower')
    for k in sorted(jobs): print('  %3d  %3d  %8.1f  %10.2f  %12.3f       %.3f / %.3f / %.3f'%(*k,jobs[k]/turns,time[k],late[k],*[same[(*k,w)] for w in('higher','same','lower')]))
