"""Cost of named functions with all they call, ms a second of trace and a frame (12/25). usage: part_cost.py <word[,word]> <pack:frames a second> ..."""
import sys,pickle,collections as Co
for a in sys.argv[2:]:
    p,_,fps=a.rpartition(':'); D=pickle.load(open(p,'rb')); F,st=D['F'],D['st']; W={i for i,f in enumerate(F) if any(w in f for w in sys.argv[1].split(','))}
    span=(max(c[0] for c in D['cs'])-min(c[0] for c in D['cs']))/1e6; n,own=0,Co.Counter()
    for k in D['sm']:
        v=st.get(k) or ()
        if W.intersection(v): n+=1; own[F[v[0]].split('!')[-1][-52:]]+=1
    print('%s: %.0f ms a second, %.2f ms a frame | '%(p,n/span,n/span/float(fps)),', '.join('%s %.0f'%(f,c/span) for f,c in own.most_common(9)))
