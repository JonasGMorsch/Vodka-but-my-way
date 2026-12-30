import statistics as S,json,os,itertools
W='@WORK@/GTA6/PrivateBuildV8/cache/loop-fly/ticks/'
q=lambda v,p:sorted(v)[min(len(v)-1,int(p*len(v)))]
def load(n): return [tuple(int(x)/1e4 for x in l.split(',')) for l in open(W+n+'.csv') if l.count(',')==1 and l.strip()[-1].isdigit()]
def sim(T,K,band,gain,pause=250,cap=66.67,drop=0):
    """what the game would be given at each tick, knowing only the pictures shown before it"""
    out=[None]; debt=0.0; j=0
    for i in range(1,len(T)):
        now=T[i][0]; real=now-T[i-1][0]
        while j<len(T) and T[j][1]<=now: j+=1
        P=[T[k][1]-T[k-1][1] for k in range(max(1,j-K),j)]
        if real>pause or len(P)<3: out.append(min(real,cap)); debt=0.0; continue
        est=S.median(P); debt+=real
        if debt-est>drop>0: debt=est+drop
        step=min(max(est+(debt-est)*gain,est*(1-band)),est*(1+band)); step=max(step,1.0); debt-=step; out.append(step)
    return out,debt
def judge(T,st,a,b):
    e=[];jerk=[]
    for i in range(a+1,b):
        pic=T[i][1]-T[i-1][1]
        if st[i] is None or pic>250: continue
        e.append(abs(st[i]-pic)); jerk.append(abs((st[i]/pic)-1)*100)
    return S.mean(e),q(e,.5),q(e,.9),q(e,.99),max(e),100*sum(x>25 for x in jerk)/len(jerk)
for n in('free','even'):
    T=load(n); a,b=400,len(T); real=[None]+[min(y[0]-x[0],66.67) for x,y in zip(T,T[1:])]
    print('==',n,len(T)); print('  as the game does it   mean %.2f mid %.2f 1in10 %.1f 1in100 %.1f most %.0f | frames whose speed is off by over 25%%: %.1f%%'%judge(T,real,a,b))
    best=[]
    for K,band,gain in itertools.product((3,5,8,12),(.05,.1,.15,.25),(.05,.1,.2,.4)):
        st,debt=sim(T,K,band,gain); r=judge(T,st,a,b); run=0;mx=0;d=0
        for i in range(a,b): d+=min(T[i][0]-T[i-1][0],250)-st[i]; mx=max(mx,abs(d))
        best.append((r[0]+r[5]/4,K,band,gain,r,mx))
    best.sort()
    for c in best[:5]: print('  %2d pictures, band %.2f, gain %.2f  mean %.2f mid %.2f 1in10 %.1f 1in100 %.1f most %.0f | over 25%%: %.1f%% | clock behind at most %.0f ms'%(c[1],c[2],c[3],*c[4],c[5]))
