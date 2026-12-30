"""12/27: borders between stretches of draws into the same targets in a written-down frame: at the end of a list or within one, and what stands between. usage: borders.py <list.txt>"""
import re,sys,collections as C
L=open(sys.argv[1],encoding='utf8',errors='replace').read().splitlines(); ran=L[0].split()[1:]; order={x.lstrip('c'):i for i,x in enumerate(ran)}
rows=[]
for l in L[1:]:
    m=re.match(r'(\d+)\.(\d+) (\S) (\S+) (.*)',l)
    if m and m[1] in order: rows.append((order[m[1]],int(m[2]),m[5]))
rows.sort(key=lambda r:r[:2]); last={}; seq=[]; prev=None
for i,(li,n,t) in enumerate(rows):
    m=re.search(r' TO \[([^\]]*)\]',t); k=m[1] if m else None; w=re.findall(r'WAIT (\w+) \[([^\]]*)\]',t)
    if not seq or k!=prev or seq[-1][1]!=li: seq.append([k,li,1,w,re.split(r'[ =]',t)[0]]) 
    else: seq[-1][2]+=1
    prev=k
P=[s for s in seq]; same=C.Counter(); ex=[]
for i,s in enumerate(P):
    if not s[0]: continue
    j=i-1; between=[]
    while j>=0 and P[j][0]!=s[0] and len(between)<4: between.append('%s x%d'%((P[j][0] or P[j][4])[:34],P[j][2])); j-=1
    if j<0 or P[j][0]!=s[0]: same['first or far']+=1; continue
    kind=('next list' if P[j][1]!=s[1] else 'same list')+(', nothing between' if not between else ', something between'); same[kind]+=1
    n=s[0].count(':Target'); ex.append((n,kind,P[j][1],s[1],P[j][2],s[2],between[:3],[(a,b[:40]) for a,b in s[3]][:3]))
print(len(P),'stretches;',dict(same))
for e in ex:
    if e[0]>=5: print(e)
d=[e for e in ex if e[0]==0]; print('depth only:',C.Counter(e[1] for e in d))
