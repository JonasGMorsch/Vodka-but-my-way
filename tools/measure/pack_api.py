"""Driver and D3D time (12/25), ms a second, by the function of ours that called. usage: pack_api.py <pack> [rows]"""
import sys,pickle,re,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); F,st=D['F'],D['st']
def cl(f):
    f=f.replace('larp-134-v6.exe!',''); q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return f[-70:]
C=[cl(f) for f in F]; api=[bool(re.match(r'(amdxc64|amdxx64|D3D12Core|d3d12|dxgi|DXGI)',f,re.I)) for f in F]; own=['larp_' in f or 'vodka' in f or 'hustler_pc' in f for f in F]
pair=Co.Counter(); tot=Co.Counter(); n=0
for k in D['sm']:
    v=st.get(k)
    if not v: continue
    n+=1
    if not any(api[x] for x in v[:12]): continue
    i=next((j for j,x in enumerate(v) if own[x]),None)
    if i is None or not any(api[x] for x in v[:i]): continue
    w=next((C[x].split('::')[-1] for x in reversed(v[:i]) if 'Direct3D12' in F[x]),'?')
    o=[C[x].split('larp_gpu::')[-1] for x in v[i:i+2]]
    tot[w]+=1; pair[(w,' < '.join(o))]+=1
span=(max(c[0] for c in D['cs'])-min(c[0] for c in D['cs']))/1e6; r=len(D['sm'])/max(n,1)/span
print('driver and D3D under ours: %.0f ms a second'%(sum(tot.values())*r))
for w,c in tot.most_common(14): print('%7.1f %s'%(c*r,w))
print()
for (w,o),c in pair.most_common(int(sys.argv[2]) if len(sys.argv)>2 else 30): print('%7.1f %-32s %s'%(c*r,w,o))
