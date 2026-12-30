"""Length of each run of a function on one thread, wall time, from samples (12/25). usage: pass_len.py <pack> <regex> [gap ms=0.6]"""
import sys,pickle,re,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); F,st=D['F'],D['st']; W={i for i,f in enumerate(F) if re.search(sys.argv[2],f)}; gap=float(sys.argv[3])*1e3 if len(sys.argv)>3 else 600
T=Co.defaultdict(list)
for (t,tid),v in st.items():
    if W.intersection(v): T[tid].append(t)
L=[]
for tid,ts in T.items():
    ts.sort(); a=b=ts[0]
    for t in ts[1:]+[1e18]:
        if t-b>gap: L.append((b-a,a,tid)); a=t
        b=t
L=[x for x in L if x[0]>300]; span=(max(c[0] for c in D['cs'])-min(c[0] for c in D['cs']))/1e6
d=sorted(x[0]/1e3 for x in L); q=lambda p:d[int(p*(len(d)-1))]
print('%d runs, %.1f a second; ms: median %.1f, p90 %.1f, p99 %.1f, longest %.1f; total %.0f ms a second'%(len(L),len(L)/span,q(.5),q(.9),q(.99),d[-1],sum(d)/span))
