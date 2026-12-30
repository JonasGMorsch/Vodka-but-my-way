"""How long threads are held up under a function (12/25): asleep (by switch stacks) and running (by samples) with it anywhere on the stack.
usage: py -3.11 -I held_up.py <pack.pkl> <fps> <regex>  (ms a frame, times a frame, longest; by thread; and what the sleeper's innermost of ours was)"""
import sys,pickle,re,collections as C
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); R=re.compile(sys.argv[3]); F,st,N=D['F'],D['st'],D['names']
T=[c[0] for c in D['cs']]; sec=(max(T)-min(T))/1e6; fr=sec*fps; hit={i for i,f in enumerate(F) if R.search(f)}
def s(f):
    f=f.replace('larp-134-v6.exe!',''); p=None
    while p!=f: p=f; f=re.sub(r'<[^<>]*>','',f)
    return f[-50:]
off={}; S=C.Counter(); H=C.Counter(); L=[]; W=C.Counter()
for t,new,old,cpu,why in D['cs']:
    off[old]=t
    if new in off:
        v=st.get((t,new)); d=(t-off.pop(new))/1e3
        if v and hit.intersection(v):
            j=next(k for k,i in enumerate(v) if i in hit); n=(N.get(new) or '?')[:26]
            S[n]+=d; H[n]+=1; L.append((d,t/1e6,n)); W[' < '.join(s(F[i]) for i in v[max(0,j-3):j+1] if F[i].startswith('larp-134'))]+=d
R2=C.Counter(); I=C.Counter()
for k in D['sm']:
    v=st.get(tuple(k[:2]))
    if v and hit.intersection(v):
        j=next(q for q,i in enumerate(v) if i in hit); R2[(N.get(k[1]) or '?')[:26]]+=1; I[' < '.join(s(F[i]) for i in v[max(0,j-1):j+1])]+=1
print('asleep under it %.2f ms a frame in %.1f sleeps; running %.2f ms'%(sum(S.values())/fr,sum(H.values())/fr,sum(R2.values())/fr)); L.sort(reverse=True)
print('sleeps over 1 ms: %.2f a frame, over 3 ms: %.2f, longest %s'%(sum(d>1 for d,*_ in L)/fr,sum(d>3 for d,*_ in L)/fr,['%.1f'%d for d,*_ in L[:6]]))
for k,v in S.most_common(10): print('  asleep %6.3f ms in %5.2f  running %6.3f  %s'%(v/fr,H[k]/fr,R2[k]/fr,k))
print('waits:'); [print('  %6.3f %s'%(v/fr,k)) for k,v in W.most_common(8)]; print('running, by what is under it:'); [print('  %6.3f %s'%(v/fr,k)) for k,v in I.most_common(14)]
