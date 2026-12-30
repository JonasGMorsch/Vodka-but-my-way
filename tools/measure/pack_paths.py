"""The commonest paths of ours above a top frame (12/25). usage: pack_paths.py <pack> <regex top> <regex that must be in the stack> [depth] [rows]"""
import sys,pickle,re,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); F,st=D['F'],D['st']; W=re.compile(sys.argv[2]); M=re.compile(sys.argv[3]); dep=int(sys.argv[4]) if len(sys.argv)>4 else 5
def cl(f):
    f=f.replace('larp-134-v6.exe!',''); q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return re.sub(r'(larp_gpu|larp_hle::modules)::','',f)[-60:]
C=[cl(f) for f in F]; lib=[bool(re.match(r'(alloc|core|std|hashbrown|lections|smallvec|enum2\$|ntoskrnl|ntdll|vcruntime|KernelBase|"Unk)',c)) or 'btree' in c for c in C]
g=[bool(W.search(c)) for c in C]; m=[bool(M.search(c)) for c in C]; own=Co.Counter(); n=0
for k in D['sm']:
    v=st.get(k)
    if not v: continue
    n+=1
    if g[v[0]] and any(m[x] for x in v): own[' < '.join([C[x] for x in v if not lib[x]][:dep])]+=1
span=(max(c[0] for c in D['cs'])-min(c[0] for c in D['cs']))/1e6; r=len(D['sm'])/max(n,1)/span
for f,c in own.most_common(int(sys.argv[5]) if len(sys.argv)>5 else 8): print('%6.1f  %s'%(c*r,f))
