"""12/27: the hottest single instructions of the title, and by blocks of 64 bytes inside given functions. usage: title_spots.py <pack> <fps> [rva from:to ...]"""
import sys,pickle,re,collections as C,titlebase
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); F,st=D['F'],D['st']; base=titlebase.base(); span=(max(c[0] for c in D['cs'])-min(c[0] for c in D['cs']))/1e6; ipn={}
for i,f in enumerate(F):
    m=re.match(r'^"?Unknown"?!0x([0-9a-f]+)$',f)
    if m: ipn[i]=int(m[1],16)-base
c=C.Counter(ipn[st[k][0]] for k in D['sm'] if st.get(k) and st[k][0] in ipn); per=1/span/fps
if len(sys.argv)<4:
    for a,n in c.most_common(60): print('%8x %5.2f ms'%(a,n*per))
for r in sys.argv[3:]:
    a,b=[int(x,16) for x in r.split(':')]; w={x:n for x,n in c.items() if a<=x<b}; t=sum(w.values()) or 1; g=C.Counter()
    for x,n in w.items(): g[x&~63]+=n
    print('%x..%x: %.2f ms'%(a,b,t*per)); print('  blocks',' '.join('%x:%.0f%%'%(x,100*n/t) for x,n in g.most_common(14))); print('  spots ',' '.join('%x:%.1f%%'%(x,100*n/t) for x,n in sorted(w.items(),key=lambda x:-x[1])[:18]))
