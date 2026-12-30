"""CPU of the game in a window of a trace, ms a real frame, by who spends it (12/26). usage: cost_map.py <pack.pkl> <A s> <B s> <real fps> [rows]
1: by module of the sample's top. 2: every function of ours, with all it calls (inclusive) and itself. 3: by the outermost function of ours."""
import sys,pickle,re,collections as C
D=pickle.load(open(sys.argv[1],'rb')); A,B,fps=float(sys.argv[2])*1e6,float(sys.argv[3])*1e6,float(sys.argv[4]); rows=int(sys.argv[5]) if len(sys.argv)>5 else 45
F,st=D['F'],D['st']; n=(B-A)/1e6*fps
def short(f):
    f=f.replace('larp-134-v6.exe!',''); q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return f[-95:]
def mod(f):
    if f.startswith('"Unknown"'): return 'title'
    if '!' in f: return f.split('!')[0] if not f.startswith('larp-134') else 'ours'
    return 'ours'
M=[mod(f) for f in F]; S=[short(f) for f in F]
top,self_,inc,outer,both=C.Counter(),C.Counter(),C.Counter(),C.Counter(),C.Counter(); all_=0
for k in D['sm']:
    if not A<=k[0]<B: continue
    s=st.get(k); all_+=1
    if not s: top['no stack']+=1; continue
    top[M[s[0]]]+=1; ours=[x for x in s if M[x]=='ours']
    if ours:
        self_[S[ours[0]]]+=M[s[0]]=='ours'; both[(M[s[0]],S[ours[0]])]+=M[s[0]]!='ours'; outer[S[ours[-1]]]+=1
        for x in {S[y] for y in ours}: inc[x]+=1
print(f'{all_/n:.0f} ms a real frame in all'); print('by module: '+', '.join(f'{m} {c/n:.1f}' for m,c in top.most_common(14)))
print('\n  incl   self'); [print(f'{c/n:6.1f} {self_[f]/n:6.1f}  {f}') for f,c in inc.most_common(rows)]
print('\nself, largest'); [print(f'{c/n:6.2f}  {f}') for f,c in self_.most_common(rows)]
print('\nothers\' code called by ours'); [print(f'{c/n:6.2f}  {m} < {f}') for (m,f),c in both.most_common(rows)]
