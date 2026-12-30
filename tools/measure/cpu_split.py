# where a frame's CPU time goes: by module (own time), by thread, and the largest functions. usage: cpu_split.py <pkl> <fps> [top=45]
import pickle,re,sys,collections as C
D=pickle.load(open(sys.argv[1],'rb')); F,st,cs=D['F'],D['st'],D['cs']; fps=float(sys.argv[2]); top=int(sys.argv[3]) if len(sys.argv)>3 else 45
T=(max(c[0] for c in cs)-min(c[0] for c in cs))/1e6; u=1/(T*fps)
def nm(f):
    for _ in range(5): f=re.sub(r'<[^<>]*>','',f)
    return f
N=[nm(f) for f in F]; mod=C.Counter(); own=C.Counter(); n=0
for k in D['sm']:
    v=st.get(k)
    if not v: continue
    n+=1; f=N[v[0]]; m=f.split('!',1)[0]; r=f.split('!',1)[-1]
    if m.startswith('larp-134'): m='ours: '+'::'.join(r.split('::')[:3 if r.startswith('hustler') else 2])
    mod[m]+=1; own[f]+=1
print('%.1f s, %.0f ms a frame'%(T,n*u)); print('own time by module / part of ours (ms a frame):')
for m,c in mod.most_common(48): print('%7.2f  %s'%(c*u,m[:90]))
print('functions:'); [print('%7.2f  %s'%(c*u,f[-110:])) for f,c in own.most_common(top)]
