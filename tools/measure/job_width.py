"""How many of the title's job workers run at once (12/25), and what runs when few do. usage: job_width.py <title image> <pack>"""
import sys,bisect,re,struct,collections as Co
src=open(__file__.replace('job_width.py','loop_chain.py'),encoding='utf-8').read(); a=src.index("print('%.1f s walked"); src=src[:a].replace("replace('loop_chain.py'","replace('job_width.py'"); sys.argv=sys.argv[:3]+['5']; exec(src)
Wk=Co.Counter(); q8={}
for (t,tid),v in st.items():
    if any(nm[f]=='T:221c1f0' for f in v[-9:]): Wk[tid]+=1
wk=[t for t,c in Wk.most_common(60) if c>300]; print('job workers of the title:',len(wk),[ (c) for t,c in Wk.most_common(24)])
ev=[]
for t in wk:
    for x,y in run[t]: ev+=[(x,1,t),(y,-1,t)]
ev.sort(); n=0; T=Co.Counter(); last=ev[0][0]; tl=[]
for t,d,w in ev: T[n]+=t-last; tl.append((t,n+d)); last=t; n+=d
tot=sum(T.values()); print('running at once, % of the time:',{k:round(100*c/tot,1) for k,c in sorted(T.items())}); print('mean %.2f'%(sum(k*c for k,c in T.items())/tot))
# how long the pieces are
L=sorted(((y-x)/1e3 for t in wk for x,y in run[t]),reverse=True); s=sum(L); print('pieces a second %.0f; share of the work in pieces over 0.5 / 1 / 2 / 4 ms: %s'%(len(L)/tot*1e6,[round(100*sum(z for z in L if z>m)/s) for m in(.5,1,2,4)]))
tt=[z[0] for z in tl]; few=Co.Counter(); many=Co.Counter(); nf=nmn=0; mn=[t for t in N if 'title-main' in N[t]]
for t in wk+mn:
    for z in smp.get(t,[]):
        k=tl[max(bisect.bisect_right(tt,z)-1,0)][1]; v=st.get((z,t))
        if not v: continue
        fs=dict.fromkeys(nm[f] for f in v if nm[f].startswith(('T:','larp','vodka')) and nm[f] not in('T:221c1f0','T:2215ea0','larp_hle::modules::placement::title_start'))
        c=few if k<=3 else many if k>=7 else None
        if c is None: continue
        if k<=3: nf+=1
        else: nmn+=1
        for f in fs: c[f]+=1
print('\nshare of samples by function: at most 3 workers running | at least 7'); 
for f,c in few.most_common(46): print('  %5.1f %5.1f  %s'%(100*c/nf,100*many[f]/max(nmn,1),f))
