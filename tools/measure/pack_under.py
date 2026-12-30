"""What runs under a function (12/25): self time by function, ms a second. usage: pack_under.py <pack> <regex of the function> [rows]"""
import sys,pickle,re,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); F,st=D['F'],D['st']
hit={i for i,f in enumerate(F) if re.search(sys.argv[2],f)}
def cl(f):
    f=f.replace('larp-134-v6.exe!',''); q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return f[-90:]
own,par,n,m=Co.Counter(),Co.Counter(),0,0
for k in D['sm']:
    v=st.get(k)
    if not v: continue
    n+=1; at=[j for j,x in enumerate(v) if x in hit]
    if at:
        m+=1; own[cl(F[v[0]])]+=1
        if at[-1]+1<len(v): par[cl(F[v[at[-1]+1]])]+=1
span=(max(c[0] for c in D['cs'])-min(c[0] for c in D['cs']))/1e6; r=len(D['sm'])/max(n,1)/span
print('under it %.1f ms a second'%(m*r))
for f,c in own.most_common(int(sys.argv[3]) if len(sys.argv)>3 else 14): print('  self %6.1f  %s'%(c*r,f))
for f,c in par.most_common(12): print('  from %6.1f  %s'%(c*r,f))
