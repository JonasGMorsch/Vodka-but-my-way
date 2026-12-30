"""12/27: the cycle of recording: from wave to wave, and where the hand-over of a late list lies in it. usage: pass_cycle.py <passes> <frames>"""
import sys,io,contextlib,collections as C,numpy as np,bisect
src=open(__file__.replace('pass_cycle.py','pass_waves.py'),encoding='utf8').read().split("def told(")[0]
with contextlib.redirect_stdout(io.StringIO()): exec(src)
B=[S[i][0] for i in big]; E=[S[i][1] for i in big]; steady=len(big)//3
pos=[];
for t,ms in late:
    j=bisect.bisect_right(B,t)-1
    if steady<j<len(B)-2: pos.append(((t-B[j])/1e3,(t-E[j])/1e3,(B[j+1]-t)/1e3,ms,j))
p=np.array(pos); print(len(p),'late lists; hand-over after the wave began: %s; after it ended: %s; before the next: %s (10/50/90%%)'%tuple(np.percentile(p[:,k],[10,50,90]).round(1) for k in range(3)))
J=sorted({int(x) for x in p[:,4]}); lateset=set(J); U=[j for j in range(steady,len(B)-2) if j not in lateset]
def row(n,I):
    f=lambda v:'%.1f (90%% %.1f)'%(np.mean(v),np.percentile(v,90)); print('%-22s %5d: wave %s, from its end to the next %s, begin to begin %s; before it: gap %s'%(n,len(I),f([(E[j]-B[j])/1e3 for j in I]),f([(B[j+1]-E[j])/1e3 for j in I]),f([(B[j+1]-B[j])/1e3 for j in I]),f([(B[j]-E[j-1])/1e3 for j in I])))
row('usual',U); row('with a late list',J); row('the wave before those',[j-1 for j in J]); row('the wave behind those',[j+1 for j in J if j+2<len(B)])
# what is recorded when within a late frame: the passes that ended in the last ms before the hand-over
E2=C.Counter()
for a,b,c,ms,j in pos:
    t=B[int(j)]+a*1e3
    for x in W[big[int(j)]]:
        if 0<=t-(x[0]+x[1])<250: E2[nm(x[3])]+=1
print('ended within 0.25 ms before:',E2.most_common(8))
