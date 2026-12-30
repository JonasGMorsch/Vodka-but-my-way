"""Self time in library code (12/25), by the first function of ours above it, ms a second. usage: pack_std.py <pack> <regex of the top frame> [rows]"""
import sys,pickle,re,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); F,st=D['F'],D['st']; W=re.compile(sys.argv[2])
def cl(f):
    f=f.replace('larp-134-v6.exe!',''); q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return f[-80:]
C=[cl(f) for f in F]; lib=[bool(re.match(r'(alloc|core|std|hashbrown|lections|smallvec|enum2\$|ntoskrnl|ntdll|vcruntime|KernelBase)',c)) or '::btree::' in c for c in C]
t=[bool(W.search(c)) for c in C]; own=Co.Counter(); n=0
for k in D['sm']:
    v=st.get(k)
    if not v: continue
    n+=1
    if t[v[0]]:
        own[next((C[x] for x in v if not lib[x]),'?')]+=1
span=(max(c[0] for c in D['cs'])-min(c[0] for c in D['cs']))/1e6; r=len(D['sm'])/max(n,1)/span
print('%s: %.1f ms a second'%(sys.argv[2],sum(own.values())*r))
for f,c in own.most_common(int(sys.argv[3]) if len(sys.argv)>3 else 10): print('  %6.1f  %s'%(c*r,f))
