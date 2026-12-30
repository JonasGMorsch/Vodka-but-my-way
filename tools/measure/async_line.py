"""12/27: the title's own async compute: when its lists are ready, when handed over, when the card runs them, and what the graphics queue does in that time.
usage: async_line.py <frames file> [first frame] """
import sys,collections as C,numpy as np
L=C.defaultdict(list);F={}
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    p=l.split()
    if l[0]=='L' and len(p)>=11: L[int(p[1])].append((p[2],*[float(x) for x in p[3:8]],p[8],p[9],p[10]))
    elif l[0]=='F': F[int(p[1])]=(float(p[2]),float(p[3]))
first=int(sys.argv[2]) if len(sys.argv)>2 else 0
K=[k for k in sorted(F) if k>=first and 22<F[k][0]<45 and F[k][1]>18]; print(len(K),'frames',K[:1],K[-1:],'mean %.1f ms, card works %.2f'%(np.mean([F[k][0] for k in K]),np.mean([F[k][1] for k in K])))
q=C.Counter(x[0] for k in K for x in L[k]); print('lists a frame by queue',{a:round(b/len(K),1) for a,b in q.items()})
for Q in sorted(q):
    X=[x for k in K for x in L[k] if x[0]==Q]; m=lambda f:np.median([f(x) for x in X])/1e3; s=lambda f:sum(f(x) for x in X)/1e3/len(K)
    print('queue %s: a list: recorded %.2f ms, closed to handed over %.2f, handed over to the card begins %.2f, card %.3f (medians); a frame, added up: closed to handed %.1f, handed to begin %.1f, card %.2f'%(Q,m(lambda x:x[2]-x[1]),m(lambda x:x[3]-x[2]),m(lambda x:x[4]-x[3]),m(lambda x:x[5]-x[4]),s(lambda x:x[3]-x[2]),s(lambda x:x[4]-x[3]),s(lambda x:x[5]-x[4])))
# each place in the async queue's order
A=[Q for Q in q if Q!='0']
for Q in A:
    n=C.Counter(sum(x[0]==Q for x in L[k]) for k in K); most=n.most_common(1)[0][0]; print('queue',Q,'lists a frame',n.most_common(4)); S=[k for k in K if sum(x[0]==Q for x in L[k])==most]
    R=[sorted((x for x in L[k] if x[0]==Q),key=lambda x:x[4]) for k in S]; o=[min(x[4] for x in L[k] if x[0]=='0') for k in S]
    print(' place | begun closed handed | card begins ends (ms from the first graphics list on the card) | closed->handed | graphics busy meanwhile | kinds')
    for i in range(min(most,24)):
        z=[[(R[j][i][c]-o[j])/1e3 for c in range(1,6)] for j in range(len(S))]; v=np.median(z,0); print('  %2d | %6.1f %6.1f %6.1f | %6.1f %6.1f (%.2f) | %5.2f |'%(i,*v,v[4]-v[3],np.median([a[2]-a[1] for a in z])),C.Counter((R[j][i][6],R[j][i][7]) for j in range(len(S))).most_common(1)[0])
