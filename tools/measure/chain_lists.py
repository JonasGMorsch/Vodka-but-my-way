"""How the list workers' part of the chain behind each frame is made up (12/25). usage: chain_lists.py <title image> <pack>"""
import sys,re,bisect,collections as Co,statistics as S
src=open('@WORK@/victory-cache/scripts/long_frames.py',encoding='utf-8').read().split('\nLO,NO=[],[]')[0]
src=src.replace("thr[grp(tid)]+=t-x0; t=x0","SEG.append((len(out),tid,x0,t)); thr[grp(tid)]+=t-x0; t=x0").replace("    out=[]\n","    out=[]; G.update(N=N,run=run,rd=rd,st=st,F=F,main=main,nm=nm,smp=smp)\n")
SEG=[]; G={}; sys.argv=[sys.argv[0],sys.argv[1],'32',sys.argv[2]]; exec(src)
fr=walk(sys.argv[3]); N,run=G['N'],G['run']
L=[t for t,n in N.items() if n.startswith('larp-list')]; print('list threads',sorted(N[t] for t in L))
ev=[]
for t in L:
    for a,b in run.get(t,()): ev+=[(a,1),(b,-1)]
ev.sort(); T=[e[0] for e in ev]; K=[]; k=0
for _,d_ in ev: k+=d_; K.append(k)
def conc(a,b):
    c=Co.Counter(); i=bisect.bisect_right(T,a)-1; t=a
    while t<b:
        u=min(b,T[i+1]) if i+1<len(T) else b; c[K[i] if i>=0 else 0]+=u-t; t=u; i+=1
    return c
allc=Co.Counter(); seg=Co.defaultdict(list); wk=Co.Counter(); fn=Co.Counter()
for f,t,a,b in SEG:
    if t in L: allc+=conc(a,b); seg[f].append((a,b,t))
tot=sum(allc.values()); print('list workers running at once while one of them is the chain:',{k:'%.0f%%'%(100*v/tot) for k,v in sorted(allc.items())})
q=Co.Counter()
for a,d_,*_ in fr: q+=conc(a,a+d_)
z=sum(q.values()); print('over the whole of these frames:',{k:'%.0f%%'%(100*v/z) for k,v in sorted(q.items())},'| work of all of them a frame %.1f ms'%(sum(k*v for k,v in q.items())/len(fr)/1e3))
print('pieces a frame: median',S.median(len(v) for v in seg.values()),'| threads',S.median(len({x[2] for x in v}) for v in seg.values()),'| longest piece median %.1f ms'%S.median(max(b-a for a,b,_ in v)/1e3 for v in seg.values()),'| all %.1f ms'%S.mean(sum(b-a for a,b,_ in v)/1e3 for v in seg.values()))
# who comes before a piece on the chain (it woke the worker), who after
g=lambda t: re.sub(r'[\s_#:-]*\d+$','',N.get(t,'?')) if N.get(t,'?') not in('?','Unknown','') else 'game main' if t==G['main'] else 'game'
B,Af=Co.Counter(),Co.Counter(); by=Co.defaultdict(list)
for s in SEG: by[s[0]].append(s)
for v in by.values():
    for x,y in zip(v,v[1:]):      # backwards in time: y is earlier
        if x[1] in L and y[1]!=x[1]: B[g(y[1])]+=1
        if y[1] in L and y[1]!=x[1]: Af[g(x[1])]+=1
n=len(by); print('before a list piece, a frame:',{k:round(v/n,1) for k,v in B.most_common(7)}); print('after it:',{k:round(v/n,1) for k,v in Af.most_common(7)})
