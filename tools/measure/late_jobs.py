# 12/27: what a wait of the main thread ends with, and what ran all along it. usage: late_jobs.py <jobs.bin> <site hex> [us]
import sys,io,contextlib,collections as C,statistics as S
f,site=sys.argv[1],sys.argv[2]; near=float(sys.argv[3]) if len(sys.argv)>3 else 60
src=open('job_path.py',encoding='utf-8').read(); sys.argv=['x',f]; g={'__file__':'job_path.py'}
with contextlib.redirect_stdout(io.StringIO()): exec(src,g)
R,W,hz,nm,rva,main=[g[k] for k in ('R','W','hz','nm','rva','main')]; ms=1e3/hz
J=sorted((int(r[1]),int(r[0]),nm(r)) for r in R); import bisect
ends=[j[0] for j in J]; w=[(int(r[0]),int(r[1])) for r in W if int(r[6])==main and rva(int(r[3]))==site]
last=C.Counter(); lt=C.defaultdict(list); inn=C.Counter(); no=0; lens=[]
for a,b in w:
    lens.append((b-a)*ms); i=bisect.bisect_right(ends,b)
    near_=[j for j in J[max(0,i-40):i] if (b-j[0])*ms*1e3<near and j[0]>a]
    if not near_: no+=1
    else:
        j=near_[-1]; last[j[2]]+=1; lt[j[2]].append((j[0]-j[1])*ms)
    k=bisect.bisect_left(ends,a)
    for e,s,n in J[k:bisect.bisect_right(ends,b)+60]:
        if s<b: inn[n]+=(min(e,b)-max(s,a))*ms
print(len(w),'waits, middle %.2f ms; none ended within %d us before: %d'%(S.median(lens),near,no))
print('ended last (times, middle length of that run in ms):'); [print('  %-60s %4d  %.2f'%(n[:60],c,S.median(lt[n]))) for n,c in last.most_common(14)]
print('time of jobs within the wait, ms a wait:'); [print('  %-60s %.2f'%(n[:60],t/len(w))) for n,t in inn.most_common(16)]
