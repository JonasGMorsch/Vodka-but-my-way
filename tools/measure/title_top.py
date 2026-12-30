"""The title's functions by their own time, with all below them, and who calls them: ms a frame (12/26). usage: title_top.py <image> <pack> <fps> [rows]"""
import sys
src=open(__file__.replace('title_top.py','under.py'),encoding='utf-8').read(); src=src[src.index('import pickle'):src.index('W=[int(a,16)')]
fps=float(sys.argv[3]); ROW=int(sys.argv[4]) if len(sys.argv)>4 else 40; exec(src); u=1/(span*fps)
own=Co.Counter(); inc=Co.Counter(); par=Co.defaultdict(Co.Counter); hot=Co.defaultdict(Co.Counter)
for k in D['sm']:
    v=st.get(k)
    if not v: continue
    fs=[nm[x] for x in v]
    for x in {x[1] for x in fs if x[0]=='T'}: inc[x]+=1
    if fs[0][0]=='T':
        f=fs[0][1]; own[f]+=1; hot[f][fs[0][2]&~63]+=1; p=next((x[1] for x in fs[1:] if x[0]=='T' and x[1]!=f),0); par[f][p]+=1
T=sum(own.values()); print('title, own: %.1f ms a frame in %d functions; first 20: %.0f%%, 50: %.0f%%, 200: %.0f%%'%(T*u,len(own),*[100*sum(c for _,c in own.most_common(n))/T for n in(20,50,200)]))
for f,c in own.most_common(ROW): print('%6.2f own %7.2f incl  %7x  hottest 64 bytes %3.0f%%  from %s'%(c*u,inc[f]*u,f,100*hot[f].most_common(1)[0][1]/c,', '.join('%x %.0f%%'%(a,100*b/c) for a,b in par[f].most_common(3))))
