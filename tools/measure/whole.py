"""The whole game by thread kind and module, and our exe's functions by their own and inclusive time, CPU ms a frame (12/26).
usage: whole.py <pack> <fps> [rows=40]"""
import pickle,re,sys,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); ROW=int(sys.argv[3]) if len(sys.argv)>3 else 40
F,st,names,cs=D['F'],D['st'],D['names'],D['cs']; span=(max(c[0] for c in cs)-min(c[0] for c in cs))/1e6; u=1/(span*fps)
def mod(f):
    m=f.split('!')[0].lower(); return 'title' if 'unknown' in m or 'larp-image' in m else 'ours' if 'larp-134' in m else 'kernel' if m.startswith(('ntos','ntkr','hal','win32k','dxgk','amdkm','fltmgr','ntfs','wdf','dxgmms')) else m
short=[re.sub(r'\{impl#\d+\}::','',re.sub(r'<.*','',f.replace('larp-134-v6.exe!',''))) for f in F]; M=[mod(f) for f in F]
kind=lambda t:re.sub(r'[-_ #]?\d+$','',names.get(t,'?') or '?')
T=Co.defaultdict(Co.Counter); own=Co.Counter(); inc=Co.defaultdict(Co.Counter); tot=Co.Counter(); n=0
for k in D['sm']:
    v=st.get(k); g=kind(k[1]); n+=1
    if not v: T[g]['(no stack)']+=1; tot['(no stack)']+=1; continue
    m=M[v[0]]; T[g][m]+=1; tot[m]+=1
    if m=='ours': own[short[v[0]]]+=1
    for x in {short[x] for x in v if M[x]=='ours'}: inc[g][x]+=1
print('%.1f s, %.0f ms a frame. by module: %s'%(span,n*u,'  '.join('%s %.1f'%(a,c*u) for a,c in tot.most_common(12))))
for g,c in sorted(T.items(),key=lambda q:-sum(q[1].values()))[:16]: print('%7.1f  %-26s %s'%(sum(c.values())*u,g,'  '.join('%s %.1f'%(a,x*u) for a,x in c.most_common(6))))
print('\nours, own time: '); 
for a,c in own.most_common(ROW): print('  %6.2f %s'%(c*u,a[-110:]))
for g in sorted(inc,key=lambda g:-max(inc[g].values()))[:3]:
    print('\ninclusive in %s'%g)
    for a,c in inc[g].most_common(ROW): print('  %6.2f %s'%(c*u,a[-110:]))
