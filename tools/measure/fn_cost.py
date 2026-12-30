"""Own and total cost of functions of ours in a pack, ms a real frame (12/26).
usage: fn_cost.py <pack.pkl> <fps> [must be in stack=] [rows=30]"""
import sys,pickle,re,collections as C
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); must=sys.argv[3] if len(sys.argv)>3 else ''; rows=int(sys.argv[4]) if len(sys.argv)>4 else 30
F,st=D['F'],D['st']; T=[c[0] for c in D['cs']]; sec=(T[-1]-T[0])/1e6
def short(f):
    f=f.replace('larp-134-v6.exe!',''); q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return f[-70:]
S=[short(f) for f in F]; own=C.Counter(); tot=C.Counter(); n=0
for k in D['sm']:
    s=st.get(tuple(k)) or ()
    names=[S[i] for i in s]
    if must and not any(must in x for x in names): continue
    n+=1
    if names: own[names[0]]+=1
    for x in set(names): tot[x]+=1
k=1/sec/fps
print(f'{n} samples of 1 ms = {n*k:.1f} ms a frame'); print('total:'); [print(f'  {c*k:6.2f}  {x}') for x,c in tot.most_common(rows)]
print('own:'); [print(f'  {c*k:6.2f}  {x}') for x,c in own.most_common(rows)]
