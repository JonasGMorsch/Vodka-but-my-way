# 12/27: time in the driver and in D3D12 by the first of OUR functions above it, and the D3D entry right below. usage: drv.py <pkl> <fps>
import pickle,sys,re,collections as C
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); A,B=2e6,15e6; F,st=D['F'],D['st']; t0=min(c[0] for c in D['cs']); n=(B-A)/1e6*fps
def nm(q):
    for _ in range(5): q=re.sub(r'<[^<>]*>','',q)
    return q.replace('larp-134-v6.exe!','').replace('hustler_pc::','')[-60:]
N=[nm(q) for q in F]; d=[bool(re.match(r'amdxc|D3D12Core|d3d12|amdkm|dxgi|win32u',q,re.I)) for q in F]; mine=['larp-134-v6.exe!' in q and 'windows::' not in q and 'in32::' not in q for q in F]; T=C.Counter(); W=C.Counter(); tot=0
for k in D['sm']:
    if not A<=k[0]-t0<B: continue
    v=st.get(k)
    if not v or not any(d[i] for i in v[:12]): continue
    j=next((i for i,x in enumerate(v) if mine[x]),None)
    if j is None: W['(no function of ours: '+(N[v[-3]] if len(v)>2 else '')+')']+=1; tot+=1; continue
    if not any(d[i] for i in v[:j]): continue
    tot+=1; T[N[v[j]]+'  >  '+N[v[j-1]]]+=1
print('%.2f ms a frame'%(tot/n)); [print('%6.2f  %s'%(c/n,k)) for k,c in T.most_common(34)]; [print('%6.2f  %s'%(c/n,k)) for k,c in W.most_common(6)]
