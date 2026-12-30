# the step the game was given against the time its picture was seen
import json,os,statistics as S,bisect,re
W='@WORK@/GTA6/PrivateBuildV8/cache/loop-fly/'; q=lambda v,p:sorted(v)[min(len(v)-1,int(p*len(v)))]
for n in('off1','on1','on2','off2'):
    f=W+'steps/'+n+'.csv'
    if not os.path.exists(f): continue
    T=[];G=[]
    for l in open(f):
        c=l.strip().split(',')
        if len(c)==3 and c[0]=='s' and c[2]: G.append((int(c[1])/1e4,int(c[2])/1e3))
        elif len(c)==2 and c[1]: T.append((int(c[0])/1e4,int(c[1])/1e4))
    out=open(W+'steps/'+n+'.out',encoding='utf-8',errors='replace').read().replace('\0',''); fps=re.findall(r'[\d.]+ fps, 1% low [\d.]+, longest \d+ ms',out)
    g=[x[0] for x in G]; e=[];r=[];w=[];b=0;rs=[]
    for i in range(1,len(T)):
        k=bisect.bisect_left(g,T[i][0]-0.2)          # the timer runs right behind the tick's start
        if k>=len(G): break
        pic=T[i][1]-T[i-1][1]; real=T[i][0]-T[i-1][0]; st=min(G[k][1],66.67)
        if i<400 or pic>250 or real>250: continue
        e.append(abs(st-pic)); r.append(100*abs(st/pic-1)); w.append(G[k][0]-T[i][0]); b+=real-st; rs.append(abs(real-pic))
    if e: print('%-5s %5d frames %-46s | step against picture: mean %.2f mid %.2f 1in10 %.1f 1in100 %.1f most %.0f | over 25%% off: %.1f%% | true time would be mean %.2f | timer %.2f ms behind the tick | clock %.0f ms behind at the end'%(n,len(e),fps[-1:] ,S.mean(e),q(e,.5),q(e,.9),q(e,.99),max(e),100*sum(x>25 for x in r)/len(r),S.mean(rs),S.median(w),b))
