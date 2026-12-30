"""What runs while at most N of the title's job workers do (12/25): self time by function, and the tree under one function.
usage: thin_moments.py <title image> <pack> <most=3> <function, e.g. T:6d8da0> """
import sys
M=int(sys.argv[3]); R0=sys.argv[4]
src=open(__file__.replace('thin_moments.py','job_width.py'),encoding='utf-8').read(); src=src[:src.index('tt=[z[0]')].replace("replace('job_width.py'","replace('thin_moments.py'"); import io,contextlib
with contextlib.redirect_stdout(io.StringIO()): exec(src)
tt=[z[0] for z in tl]; S=Co.Counter(); TR=Co.Counter(); n=m=0; mod=Co.Counter(); jobs=Co.Counter(); Lp=Co.defaultdict(list)
mn=[t for t in N if 'title-main' in N[t]]
for t in wk+mn:
    for z in smp.get(t,[]):
        if tl[max(bisect.bisect_right(tt,z)-1,0)][1]>M: continue
        v=st.get((z,t))
        if not v: continue
        n+=1; f0=nm[v[0]]; S[f0]+=1
        ours=next((nm[f] for f in v if nm[f].startswith(('T:','larp','vodka'))),'?'); mod['title' if ours.startswith('T:') else 'ours' if ours!='?' else '?']+=1
        w=[nm[f] for f in v]
        if R0 in w:
            m+=1; k=w.index(R0); p=''
            for d,f in enumerate(reversed(w[max(0,k-14):k+1])): p+=' > '+f if p else f; TR[p]+=1
print('samples while at most %d run: %d; nearest code: %s; under %s: %.1f%%'%(M,n,{k:'%.0f%%'%(100*c/n) for k,c in mod.items()},R0,100*m/n))
print('self:'); [print('  %5.1f%%  %s'%(100*c/n,f)) for f,c in S.most_common(26)]
print('tree under %s, %% of its samples'%R0)
for p,c in sorted(TR.items(),key=lambda x:x[0]):
    if c>=0.035*m: q=p.split(' > '); print('  %5.1f %s%s'%(100*c/m,'  '*(len(q)-1),q[-1]))
