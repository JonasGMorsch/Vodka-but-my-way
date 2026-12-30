import bisect,statistics as S
W='@WORK@/GTA6/PrivateBuildV8/cache/loop-fly/steps/'
for n in('off1','on1','on2','off2'):
    T=[];G=[]
    for l in open(W+n+'.csv'):
        c=l.strip().split(',')
        if len(c)==3 and c[2]: G.append((int(c[1])/1e4,int(c[2])/1e3))
        elif len(c)==2 and c[1]: T.append((int(c[0])/1e4,int(c[1])/1e4))
    g=[x[0] for x in G]; V=[];beh=0;mx=0;fast=0;m=0
    for i in range(400,len(T)):
        k=bisect.bisect_left(g,T[i][0]-0.2)
        if k>=len(G): break
        pic=T[i][1]-T[i-1][1]; real=T[i][0]-T[i-1][0]; st=min(G[k][1],66.67)
        if pic>250 or real>250: continue
        m+=1; V.append(st/pic); beh+=min(real,66.67)-st; mx=max(mx,abs(beh)); fast+=st/pic>1.5
    ch=[abs(b-a) for a,b in zip(V,V[1:])]
    print(n,'frames',m,'| jumps ahead (moves over 1.5x its time): %d | change of speed from picture to picture: mean %.1f%%, 1 in 100 over %.0f%%'%(fast,100*S.mean(ch),100*sorted(ch)[int(.99*len(ch))]),'| clock off by at most %.0f ms, at the end %.0f'%(mx,beh))
    w=max(range(5,len(V)-9),key=lambda i:abs(V[i]-1)); 
