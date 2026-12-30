"""Who calls a function of ours (12/26): inclusive samples of <needle>, ms a second, by its callers, and what runs below it. usage: own_callers.py <pack> <needle> [rows]"""
import sys,pickle,re,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); F,st=D['F'],D['st']; N=sys.argv[2]; R=int(sys.argv[3]) if len(sys.argv)>3 else 14
def cl(f):
    f=f.replace('larp-134-v6.exe!',''); q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return f[-78:]
C=[cl(f) for f in F]; hit=[N in c for c in C]
up,lo=Co.Counter(),Co.Counter(); n=t=0
for k in D['sm']:
    v=st.get(k)
    if not v: continue
    n+=1
    i=next((len(v)-1-j for j,x in enumerate(reversed(v)) if hit[x]),None)
    if i is None: continue
    t+=1; up[' < '.join(C[x].split('hustler_pc::')[-1] for x in v[i+1:i+4])]+=1; lo[' > '.join(C[x].split('hustler_pc::')[-1] for x in reversed(v[max(0,i-3):i])) or '(itself)']+=1
span=(max(c[0] for c in D['cs'])-min(c[0] for c in D['cs']))/1e6; r=len(D['sm'])/max(n,1)/span
print('%s: %.0f ms a second'%(N,t*r)); [print('%7.1f  < %s'%(c*r,k)) for k,c in up.most_common(R)]; print(); [print('%7.1f  > %s'%(c*r,k)) for k,c in lo.most_common(R)]
