"""The stretches with the first group full and the second out (12/26): how the runs in them were come by (from the line: put matched; or handed on), how often the
workers took from the line, and the jobs' waits. usage: stretch.py <jobs.bin>"""
import sys,io,contextlib
f=__file__; src=open(f.replace('stretch.py','line_what.py'),encoding='utf-8').read(); src=src[src.index('import sys'):]
sys.argv=['x',sys.argv[1]]; __file__=f.replace('stretch.py','line_what.py')
with contextlib.redirect_stdout(io.StringIO()): exec(src)
M={}; used=set()
for n,r in enumerate(S):
    p=puts.get(int(r[2]),[]); i=bisect.bisect_right(p,(int(r[0]),1<<60))-1
    if i>=0 and (int(r[2]),i) not in used and int(r[0])-p[i][0]<20000*us: M[n]=p[i]; used.add((int(r[2]),i))
# long gaps of all the second group at once
iv=[]
bt=sorted((int(r[0]),int(r[1])) for r in S if int(r[6]) in B); end=bt[0][1]
for a,b in bt:
    if a-end>500*us: iv.append((end,a))
    end=max(end,b)
print('all of the second group out for 0.5 ms and more: %.1f times a turn, %.2f ms a turn'%(len(iv)/turns,sum(b-a for a,b in iv)/z))
sa=[int(r[0]) for r in S]; tot=Co.Counter(); w=Co.Counter(); wn=Co.Counter(); busyA=0; pr=Co.Counter(); deep=[]
for a,b in iv:
    for i in range(bisect.bisect_left(sa,a),bisect.bisect_left(sa,b)):
        r=S[i]; 
        if int(r[6]) not in A: tot['by others']+=1; continue
        busyA+=int(r[1])-int(r[0])
        if i in M:
            d=int(r[0])-M[i][0]; tot['from the line']+=1; w[nm(r)]+=d; wn[nm(r)]+=1; pr[(int(r[5])>>16&255)]+=1; deep.append(d/us)
        else: tot['handed on']+=1
print('runs in them, a turn: '+', '.join('%s %.0f'%(k,v/turns) for k,v in tot.items())+'; first group busy %.0f%%'%(100*busyA/len(A)/max(1,sum(b-a for a,b in iv))))
deep.sort(); n=len(deep); print('wait of those from the line: median %.1f us, p75 %.0f, p90 %.0f, p99 %.0f, sum %.2f ms a turn; priorities %s'%(deep[n//2],deep[n*3//4],deep[n*9//10],deep[n*99//100],sum(deep)*us/z,pr.most_common(5)))
print('by job (times a turn, mean wait us): '+', '.join('%s %.0f %.0f'%(k,wn[k]/turns,v/wn[k]/us) for k,v in w.most_common(8)))
