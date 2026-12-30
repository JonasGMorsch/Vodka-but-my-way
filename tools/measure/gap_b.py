"""The second group's gaps while the first is full and queue 0 has a line (12/26): their length, what ends them, and one stretch in full. usage: gap_b.py <jobs.bin>"""
import sys,io,contextlib
src=open(__file__.replace('gap_b.py','line_what.py'),encoding='utf-8').read(); src=src[src.index('import sys'):]
sys.argv=['x',sys.argv[1]]; f=__file__; __file__=f.replace('gap_b.py','line_what.py')
src=src.replace("        D[min(len(line),10)]+=d\n","        D[min(len(line),10)]+=d\n        SEG.append((t-d,t,len(line),list(line)[:1]))\n").replace("ev.sort(); run","SEG=[]; ev.sort(); run")
with contextlib.redirect_stdout(io.StringIO()): exec(src)
import numpy as np
G=Co.Counter(); GN=Co.Counter(); nxt=Co.Counter(); tot=0
R_={t:[r for r in S if int(r[6])==t] for t in B}; ST={t:[int(r[0]) for r in v] for t,v in R_.items()}
for a,b,n,_ in SEG:
    for t in B:
        i=bisect.bisect_right(ST[t],a); 
        if not 0<i<len(ST[t]): continue
        g=(ST[t][i]-int(R_[t][i-1][1]))/us; k='<20' if g<20 else '20-100' if g<100 else '100-500' if g<500 else '500-3000' if g<3000 else '>3000'
        G[k]+=b-a; nxt[(k,'%s q%d'%(nm(R_[t][i]),int(R_[t][i][5])>>8&255))]+=b-a
tot=sum(G.values()); print('their gaps then: '+'  '.join('%s us: %.0f%%'%(k,100*v/tot) for k,v in G.most_common()))
print('ended by: '+', '.join('%s %s %.0f%%'%(k+(100*v/tot,)) for k,v in nxt.most_common(10)))
# one stretch: the frame-like window with the most such time
w=Co.Counter(); 
for a,b,n,_ in SEG: w[a//int(1000*us)]+=b-a
k,_v=w.most_common(40)[20]; lo=k*int(1000*us); hi=lo+int(1000*us); print('\nstretch of 1 ms, such time %.0f us'%(_v/us))
for t in A+B:
    out=[]; busy=0
    for r in S:
        a,b=int(r[0]),int(r[1])
        if int(r[6])==t and b>lo and a<hi: busy+=min(b,hi)-max(a,lo); out.append('%d:%s(%.0f)p%d'%((a-lo)/us,nm(r).replace('task ',''),(b-a)/us,int(r[5])>>16&255))
    print('%s %d busy %3.0f%% n %3d  %s'%('A' if t in A else 'B',t,busy/(hi-lo)*100,len(out),' '.join(out)[:230]))
pp=Co.Counter(); mn=Co.Counter()
for r in P:
    if lo<=int(r[0])<hi: pp[(nm(r),'main' if int(r[6])==main else int(r[6]),int(r[5])>>8&255,int(r[5])>>16&255,int(r[5])>>24&255)]+=1
print('put then (job, by, queue, priority, weight): ',pp.most_common(14))
