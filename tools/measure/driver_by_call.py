# time in the graphics driver and D3D12 (own time of their modules, and of what they call) by the last function of ours above it. usage: driver_by_call.py <pkl> <fps> [rows=25]
import pickle,re,sys,collections as C
D=pickle.load(open(sys.argv[1],'rb')); F,st,cs=D['F'],D['st'],D['cs']; T=(max(c[0] for c in cs)-min(c[0] for c in cs))/1e6; u=1/(T*float(sys.argv[2])); rows=int(sys.argv[3]) if len(sys.argv)>3 else 25
def nm(f):
    for _ in range(5): f=re.sub(r'<[^<>]*>','',f)
    return f.replace('larp-134-v6.exe!','').replace('hustler_pc::','')[-64:]
N=[nm(f) for f in F]; dr=[bool(re.match(r'(amdxc|D3D12|amdxx|dxgi|dxgkrnl|dxgmms|amdkmdag|DXCore)',f)) for f in F]; W=[f.startswith('larp-134') and 'windows::' not in f for f in F]; c=C.Counter(); low=C.Counter(); n=0; Q=C.defaultdict(C.Counter)
for k in D['sm']:
    v=st.get(k)
    if not v: continue
    j=next((i for i,x in enumerate(v) if W[x]),None); up=v[:j] if j is not None else v
    if not any(dr[x] for x in up): continue
    n+=1; a=N[v[j]] if j is not None else '(no function of ours)'; api=next((N[x] for x in reversed(up) if 'windows::' in F[x] or 'D3D12' in F[x]),'?'); c[(a,api)]+=1; low[a]+=1
print('%.1f ms a frame'%(n*u)); [print('%6.2f  %-58s %s'%(x*u,a[-58:],b[-60:])) for (a,b),x in c.most_common(rows)]
