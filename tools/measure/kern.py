"""Time inside Windows and drivers: by the call of ours or the title's that asked, ms a frame (12/26). usage: kern.py <pack> <fps> [rows]"""
import pickle,re,sys,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); ROW=int(sys.argv[3]) if len(sys.argv)>3 else 30
F,st,cs,names=D['F'],D['st'],D['cs'],D['names']; u=1/((max(c[0] for c in cs)-min(c[0] for c in cs))/1e6*fps)
kind=lambda t:re.sub(r'[-_ #]?\d+$','',names.get(t,'?') or '?')
K=[f.split('!')[0].lower().startswith(('ntos','ntkr','hal','win32k','dxgk','amdkm','fltmgr','ntfs','dxgmms','fileinfo')) for f in F]
sh=lambda f:re.sub(r'\{impl#\d+\}::|impl\$\d+::','',re.sub(r'<.*','',f.replace('larp-134-v6.exe!','')))
sysc=Co.Counter(); who=Co.Counter(); top=Co.Counter()
for k in D['sm']:
    v=st.get(k)
    if not v or not K[v[0]]: continue
    i=0
    while i<len(v) and K[v[i]]: i+=1
    s=[F[x].split('!')[-1] for x in v[:i]]; e=next((x for x in reversed(s) if x.startswith(('Nt','KiPage','KiInterrupt','KiDpc','KiIpi','KxIsr','KiExecuteAllDpcs','KiApc','MmAccess'))),s[-1])
    us=[F[x] for x in v[i:] if 'larp-134' in F[x] or 'nknown' in F[x]]
    w=[sh(x) for x in us if not re.search(r'std::|core::|alloc::|windows::|lock|futex|Condvar',x)][:1]
    sysc[e]+=1; who[(kind(k[1]),e,(w[0] if w else '?')[-60:])]+=1; top[s[0]]+=1
print('by call: '+'  '.join('%s %.2f'%(a,c*u) for a,c in sysc.most_common(24)))
print('hot: '+'  '.join('%s %.2f'%(a,c*u) for a,c in top.most_common(16)))
for a,c in who.most_common(ROW): print('%6.2f %s'%(c*u,' | '.join(a)))
