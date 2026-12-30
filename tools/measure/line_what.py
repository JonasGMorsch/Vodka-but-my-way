"""What lies in line in queue 0 while the first group is full and nobody of the second is in a job (12/26). usage: line_what.py <jobs.bin>"""
import sys,io,contextlib
src=open(__file__.replace('line_what.py','job_order.py'),encoding='utf-8').read(); sys.argv=['x',sys.argv[1]]; g={'__file__':__file__.replace('line_what.py','job_order.py')}
with contextlib.redirect_stdout(io.StringIO()): exec(src,g)
P,puts,hz,turns,bisect,Co,S,nm,main=[g[k] for k in('P','puts','hz','turns','bisect','Co','S','nm','main')]; us=hz/1e6; z=hz/1e3*turns
qs=Co.defaultdict(Co.Counter)
for r in S: qs[int(r[6])][int(r[5])>>8&255]+=1
A=[t for t,c in qs.items() if c[0]>.8*sum(c.values())]; B=[t for t,c in qs.items() if t not in A and c[1]>.4*sum(c.values())]
used=set(); ev=[]; 
for n,r in enumerate(S):
    q=int(r[5])>>8&255; t=int(r[6]); k=0 if t in A else 1 if t in B else 2
    ev.append((int(r[0]),1,k,n)); ev.append((int(r[1]),0,k,n))
    if q==0:
        p=puts.get(int(r[2]),[]); i=bisect.bisect_right(p,(int(r[0]),1<<60))-1; key=(int(r[2]),i); i=-1 if key in used else i; used.add(key)
        if i>=0 and int(r[0])-p[i][0]<20000*us: ev.append((p[i][0],2,p[i][1],n)); ev.append((int(r[0]),3,0,n))
ev.sort(); run=[0,0,0]; line={}; last=ev[0][0]; W=Co.Counter(); X=Co.Counter(); D=Co.Counter(); N=Co.Counter(); inA=set(); H=Co.Counter(); el=[]; start=None
for t,e,k,n in ev:
    d=t-last; last=t
    if run[0]==len(A) and run[1]==0 and line and d>0:
        for m in line: W[nm(S[m])]+=d
        for m in inA: H[nm(S[m])]+=d/len(A)
        D[min(len(line),10)]+=d
        if start is None: start=t-d
    elif start is not None and d>0: el.append(t-d-start); start=None
    if e==1: run[k]+=1; (inA.add(n) if k==0 else 0)
    elif e==0: run[k]-=1; inA.discard(n)
    elif e==2: line[n]=k; N[nm(S[n])]+=1
    else: line.pop(n,None)
el.sort()
print('A full, B out, line in queue 0: %.2f ms a turn in %.1f pieces, median %.0f us, p90 %.0f, max %.0f'%(sum(el)/z,len(el)/turns,el[len(el)//2]/us,el[int(len(el)*.9)]/us,el[-1]/us))
print('length of the line: '+'  '.join('%d%s: %.0f%%'%(k,'+' if k==10 else '',100*v/sum(D.values())) for k,v in sorted(D.items())))
print('in line (ms a turn x jobs): '+', '.join('%s %.2f'%(a,c/z) for a,c in W.most_common(12)))
print('A is in: '+', '.join('%s %.2f'%(a,c/z) for a,c in H.most_common(12)))
