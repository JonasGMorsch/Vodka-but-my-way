"""12/29: a live switch turned while standing (live-turns.ps1): the card's time and the frame's, on against off, neighbours in time. usage: turns_read.py <run> <live log> [names at most]"""
import re,sys,bisect,statistics as S,collections as C
sec=lambda s:(lambda h,m,x:int(h)*3600+int(m)*60+float(x))(*s.split(':'))
L=[(sec(a),int(b)) for a,b in (l.split() for l in open(sys.argv[2]) if l.strip())]; W=[a for a,_ in L]; T=[]; fps=[]
for l in open(sys.argv[1]+'/victory.log',encoding='utf8',errors='replace'):
    if "card's time per frame over" not in l: continue
    t=sec(l[11:26]); m=re.search(r'worked ([\d.]+) ms of ([\d.]+)',l); w,f=float(m[1]),float(m[2]); G=C.defaultdict(float); n=C.defaultdict(float)
    for ms,x in re.findall(r'\| ([\d.]+) ms \([\d.]+x\) ([^|]*)',l):
        x=x.strip(); G['compute' if x.startswith('cs=') else 'draws' if x.startswith('draws') else 'copies' if x.startswith('copies') else 'ours' if x.startswith('lists') else 'other']+=float(ms); n[x[:60]]+=float(ms)
    i=bisect.bisect_right(W,t)-1
    # the whole window of 30 frames, and the 0.3 s it takes to be read, lie behind the last turn
    if i>=0 and w>15 and t-30*f/1000-.35>=W[i]: T.append((t,i,L[i][1],w,f,G,n))
B=C.defaultdict(list); [B[x[1]].append(x) for x in T]; K=sorted(B); D=[]; Dk=C.defaultdict(list); Dn=C.defaultdict(list)
med=lambda v,j:S.median(x[j] for x in v)
for a,b,c in zip(K,K[1:],K[2:]):
    if c-a!=2 or B[b][0][2]==B[a][0][2]: continue
    A,M,Z=B[a],B[b],B[c]
    if abs(med(A,3)-med(Z,3))>.6: continue
    s=1 if M[0][2]>A[0][2] else -1; D.append([s*(med(M,j)-(med(A,j)+med(Z,j))/2) for j in(3,4)])
    for k in M[0][5]: Dk[k].append(s*(S.median(x[5][k] for x in M)-(S.median(x[5][k] for x in A)+S.median(x[5][k] for x in Z))/2))
    for k in M[0][6]: Dn[k].append(s*(S.median(x[6].get(k,0) for x in M)-(S.median(x[6].get(k,0) for x in A)+S.median(x[6].get(k,0) for x in Z))/2))
n=len(D); e=lambda v:S.stdev(v)/len(v)**.5
print(n,'triples; standing at',', '.join('%.1f'%S.median(x[3] for x in B[k]) for k in K[::4]))
for j,k in enumerate(('card works','frame takes')): v=[d[j] for d in D]; print('%-12s %+.3f ms on against off (+-%.3f, median %+.3f)'%(k,S.mean(v),e(v),S.median(v)))
print('  '.join('%s %+.3f (+-%.3f)'%(k,S.mean(v),e(v)) for k,v in Dk.items() if len(v)>2))
r=sorted((S.mean(v),k,e(v)) for k,v in Dn.items() if len(v)>=n*.7)
for m,k,x in r[:int(sys.argv[3]) if len(sys.argv)>3 else 8]+r[-5:]: print('   %+.4f +-%.4f %s'%(m,x,k))
