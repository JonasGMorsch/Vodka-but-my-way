import sys,io,contextlib
f=__file__; src=open(f.replace('line_long.py','job_order.py'),encoding='utf-8').read(); __file__=f.replace('line_long.py','job_order.py')
with contextlib.redirect_stdout(io.StringIO()): exec(src)
z=hz/1e3*turns
# runs of each job address in order; a put is used by the first run behind it
own={}; used={}
byaddr=Co.defaultdict(list)
for r in S: byaddr[int(r[2])].append(int(r[0]))
T=Co.Counter(); J=Co.defaultdict(Co.Counter); n=Co.Counter()
for a,b,cur,k in CH:
    d=b-a; h='>200' if d>200*us else '50-200' if d>50*us else '<50'
    ad=int(cur[2]); p=puts[ad]; i=bisect.bisect_right(p,(int(cur[0]),1<<60))-1; pt=p[i][0]
    l=byaddr[ad]; first=l[bisect.bisect_left(l,pt)]
    k='put used by an earlier run' if first!=int(cur[0]) else 'real'
    T[(h,k)]+=d; n[(h,k)]+=1; J[(h,k)][nm(cur)+' p%d'%(int(cur[5])>>16&255)]+=d
for k,v in sorted(T.items()): print(k,'%.2f ms a turn, %.1f jobs;'%(v/z,n[k]/turns),', '.join('%s %.2f'%(a,c/z) for a,c in J[k].most_common(7)))
