import sys,swap,re
L=swap.load(sys.argv[1]); i=int(sys.argv[2]); g=[]
for c in L[i]:
    w=sorted(t for t,m in c[1].items() if 'w' in m); k=(c[0][:44],tuple(w)[:5])
    if g and g[-1][0]==k: g[-1][1]+=1
    else: g.append([k,1])
for k,n in g: print(n,k)
