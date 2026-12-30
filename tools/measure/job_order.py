"""What a better order of the title's queue could win (12/25): for each job on the chain behind the main thread's waits, its time in the queue split into
'every worker busy' (until the first worker takes any job after the put) and 'others went first'; and which jobs went first. usage: job_order.py <jobs.bin> [rows]"""
import sys
src=open(__file__.replace('job_order.py','job_path.py'),encoding='utf-8').read(); ROWS=int(sys.argv[2]) if len(sys.argv)>2 else 14
sys.argv=sys.argv[:2]
src=src.replace("d=t-max(s,pt); T[2]","d=t-max(s,pt); CH.append((max(s,pt),t,cur,k)); T[2]")
CH=[]; exec(src[:src.index("for k,T in sorted(tot.items()")])
S=R[np.argsort(R[:,0],kind='stable')]; sf=S[:,0].astype(np.int64); q=(S[:,5]>>8)&255; pr=(S[:,5]>>16)&255
busy=skip=0; First=Co.Counter(); Late=Co.defaultdict(lambda:[0,0,0]); names={}; prio=Co.Counter()
for a,b,cur,k in CH:
    if b-a<us: continue
    cq=int(cur[5])>>8&255; cp=int(cur[5])>>16&255
    i=bisect.bisect_right(sf,a); j=bisect.bisect_left(sf,b); m=[x for x in range(i,j) if q[x]==cq]
    if not m: busy+=b-a; continue
    f=int(sf[m[0]]); busy+=f-a; skip+=b-f; L=Late[nm(cur)]; L[0]+=b-f; L[1]+=1; L[2]+=len(m)
    for x in m: First['%s (priority %d%s)'%(nm(S[x]),pr[x],'' if pr[x]!=cp else ', the same')]+=(b-f)/len(m)
z=hz/1e3*turns
print('%d turns. on the chain in the queue, ms a turn: every worker busy %.2f, others went first %.2f'%(turns,busy/z,skip/z))
print('late jobs: ms a turn, times a turn, jobs that went first each'); 
for n,L in sorted(Late.items(),key=lambda x:-x[1][0])[:ROWS]: print('  %6.3f %6.2f %6.1f  %s'%(L[0]/z,L[1]/turns,L[2]/L[1],n))
print('who went first (share of that time):')
for n,c in First.most_common(ROWS): print('  %5.1f%%  %s'%(100*c/max(1,skip),n))
