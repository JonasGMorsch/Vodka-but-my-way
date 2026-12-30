"""The jobs that hold the title's queue empty (12/25). Episodes with at most K workers on a job (gaps under 60 us joined): where the main thread stands, which
jobs run through them (by the job's own function), and who ends them (the thread that readies the next worker, and the job it is in).
usage: starved_jobs.py <title image> <pack> [K=3] [rows=22]"""
import sys
ROW=int(sys.argv[4]) if len(sys.argv)>4 else 22
src=open(__file__.replace('starved_jobs.py','starved.py'),encoding='utf-8').read(); a=src.index("who=Co.Counter()"); exec(src[:a].replace("replace('starved.py'","replace('starved_jobs.py'"))
ep=[]
for s,e in low:
    if ep and s-ep[-1][1]<60: ep[-1][1]=e
    else: ep.append([s,e])
ep=[x for x in ep if x[1]-x[0]>=150]; TE=sum(e-s for s,e in ep); ES=[s for s,_ in ep]
fr=tot/1e6*37.8
print('episodes of 150 us and more: %d, %.1f%% of the time, %.2f ms and %.1f times a frame; longest %.1f ms'%(len(ep),100*TE/tot,TE/1e3/fr,len(ep)/fr,max(e-s for s,e in ep)/1e3))
def inep(t):
    i=bisect.bisect_right(ES,t)-1
    return i if i>=0 and t<ep[i][1] else None
def root(v):
    f=[nm[x] for x in v]; i=next((i for i in range(len(f)-1,-1,-1) if f[i]==SEM),None)
    if i is None: return None
    T_=[x for x in f[:i] if x.startswith('T:')]
    return T_[-1:] and ' > '.join(reversed(T_[-3:])) or 'loop'
main=next(t for t in N if N[t]=='title-main')
J=Co.Counter(); JE=Co.defaultdict(set); M=Co.Counter(); n=0
for k in D['sm']:
    v=st.get(k)
    if not v: continue
    i=inep(k[0])
    if i is None: continue
    if k[1] in wk:
        r=root(v); n+=1; J[r]+=1; JE[r].add(i)
nsm=len(D['sm']); per=tot/ max(1,nsm)
print('\njobs running through them (samples %d; share, and in how many episodes):'%n)
for r,c in J.most_common(ROW): print('  %5.1f%% %5d  %s'%(100*c/n,len(JE[r]),r))
# the main thread's place
out=None; W=Co.Counter(); run=0
def ov2(a,b):
    i=max(0,bisect.bisect_right(ES,a)-1); o=0
    while i<len(ep) and ep[i][0]<b: o+=max(0,min(b,ep[i][1])-max(a,ep[i][0])); i+=1
    return o
for c in D['cs']:
    if c[1]==main and out is not None:
        o=ov2(out,c[0]); v=st.get((c[0],main))
        if o: W[' < '.join([nm[x] for x in v if nm[x].startswith('T:')][:5]) if v else '?']+=o
        out=None
    if c[2]==main: out=c[0]
run=sum(ov2(s,e) for s,e in iv[main])
print('\nthe main thread then: runs %.1f%%; asleep:'%(100*run/TE))
for s,o in W.most_common(12): print('  %5.1f%%  %s'%(100*o/TE,s))
# who ends them
rd=sorted(x for x in D['rd'] if x[2] in wk); rt=[x[0] for x in rd]; samp=Co.defaultdict(list)
for k in D['sm']: samp[k[1]].append(k[0])
B_=Co.Counter(); BL=Co.Counter()
for s,e in ep:
    i=bisect.bisect_right(rt,e+5)-1
    if i<0 or rt[i]<e-400: B_['no waking near']+=e-s; continue
    by=rd[i][1]; what='worker' if by in wk else str(N.get(by,by)); B_[what]+=e-s
    q=samp.get(by,[]); j=bisect.bisect_right(q,rt[i])-1
    if j>=0 and rt[i]-q[j]<1500 and (q[j],by) in st:
        v=st[(q[j],by)]; r=root(v) if by in wk else ' > '.join(reversed([nm[x] for x in v if nm[x].startswith('T:')][-5:])); BL['%s: %s'%(what,r)]+=e-s
print('\nended by (share of their time):'); 
for s,o in B_.most_common(8): print('  %5.1f%%  %s'%(100*o/TE,s))
print('  what it was in (last sample before):')
for s,o in BL.most_common(ROW): print('  %5.1f%%  %s'%(100*o/TE,s))
