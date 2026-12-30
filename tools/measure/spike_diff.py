"""12/27: what one thread does (and sleeps in) during a stretch, against the rest, ms a second. usage: spike_diff.py <pack> <tid> <from s> <to s> [rows]"""
import sys,pickle,re,collections as C,titlebase
D=pickle.load(open(sys.argv[1],'rb')); T=int(sys.argv[2]); a,b=float(sys.argv[3])*1e6,float(sys.argv[4])*1e6; R=int(sys.argv[5]) if len(sys.argv)>5 else 40
F,st=D['F'],D['st']; base=titlebase.base(); end=max(c[0] for c in D['cs'])
def nm(f):
    m=re.match(r'^"?Unknown"?!0x([0-9a-f]+)$',f)
    if m: return 't:%x'%(int(m[1],16)-base)
    f=f.replace('larp-134-v6.exe!','')
    for _ in range(4): f=re.sub(r'<[^<>]*>','',f)
    return f[-80:]
N=[nm(f) for f in F]; run=[0,0]; on=None; A=[C.Counter(),C.Counter()]; O=[C.Counter(),C.Counter()]
for k in D['sm']:
    if k[1]!=T or not st.get(k): continue
    i=0 if a<=k[0]<b else 1; run[i]+=1; O[i][N[st[k][0]]]+=1
    for x in {N[y] for y in st[k]}: A[i][x]+=1
s=((b-a)/1e6,(end-(b-a))/1e6); print('thread %d runs %.0f ms a second in the stretch, %.0f else'%(T,run[0]/s[0],run[1]/s[1]))
for t,c in(('with what it calls',A),('own',O)):
    print(t); d={x:c[0][x]/s[0]-c[1][x]/s[1] for x in c[0]}
    for x,v in sorted(d.items(),key=lambda z:-z[1])[:R]: print('  %6.0f  (%5.0f against %5.0f) %s'%(v,c[0][x]/s[0],c[1][x]/s[1],x))
