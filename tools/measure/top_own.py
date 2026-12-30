"""Our exe's functions by self time (12/25), ms a second, with library time given to the caller of ours. usage: top_own.py <pack> [rows]"""
import sys,pickle,re,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); F,st=D['F'],D['st']
def cl(f):
    f=f.replace('larp-134-v6.exe!',''); q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return f[-90:]
C=[cl(f) for f in F]; own=[bool(re.match(r'.*larp_|.*vodka|.*hustler_pc',f)) for f in F]; lib=[bool(re.match(r'(alloc|core|std|hashbrown|lections|smallvec|enum2\$|vcruntime|windows)',c)) or '::btree::' in c for c in C]
s,l=Co.Counter(),Co.Counter(); n=0
for k in D['sm']:
    v=st.get(k)
    if not v: continue
    n+=1
    if own[v[0]] and not lib[v[0]]: s[C[v[0]]]+=1
    elif lib[v[0]]:
        o=next((x for x in v if not lib[x]),None)
        if o is not None and own[o]: l[C[o]]+=1
span=(max(c[0] for c in D['cs'])-min(c[0] for c in D['cs']))/1e6; r=len(D['sm'])/max(n,1)/span
t=s+l
print('ours with library: %.0f ms a second'%(sum(t.values())*r))
for f,c in t.most_common(int(sys.argv[2]) if len(sys.argv)>2 else 60): print('%6.1f (%5.1f own) %s'%(c*r,s[f]*r,f))
