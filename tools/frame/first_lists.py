import collections as C,statistics as S
F=C.defaultdict(list)
for l in open('lists.txt'):
    if l[0]=='L':
        p=l.split()
        if p[2]=='0': F[int(p[1])].append(([float(x) for x in p[3:8]],p[8],p[9]))
fr=[f for f in sorted(F) if f>300][-1500:-60]; D=C.defaultdict(list); H=C.defaultdict(list); G=C.defaultdict(list); K=C.defaultdict(C.Counter); N=C.Counter(len(F[f]) for f in fr); print('lists a frame',N.most_common(4))
n=N.most_common(1)[0][0]
for f in fr:
    g=sorted(F[f],key=lambda x:x[0][3])
    if len(g)!=n: continue
    for i,(v,a,b) in enumerate(g): D[i].append((v[4]-v[3])/1000); H[i].append((v[3]-v[2])/1000); K[i][a,b]+=1; G[i].append((v[2]-g[0][0][2])/1000)
t=0
for i in range(n):
    m=S.median(D[i]); t+=m
    print('%2d  %6.3f ms (sum %6.2f)  handed in %6.2f ms after the frame\'s first, %5.1f ms before it runs  %s'%(i,m,t,S.median(G[i]),S.median(H[i]),K[i].most_common(1)[0][0]))
