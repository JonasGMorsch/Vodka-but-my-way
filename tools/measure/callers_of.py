# 12/27: who brings a module's time about: samples whose innermost frame lies in it, by the first frames outside. usage: callers_of.py <pkl> <fps> <regex of the module> [levels=3] [rows=40] [from] [to]
import pickle,sys,re,collections as C
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); M=re.compile(sys.argv[3]); lv=int(sys.argv[4]) if len(sys.argv)>4 else 3; rows=int(sys.argv[5]) if len(sys.argv)>5 else 40
A,B=[float(x)*1e6 for x in (sys.argv[6:8] or ('2','15'))]; F,st=D['F'],D['st']; t0=min(c[0] for c in D['cs']); n=(B-A)/1e6*fps
def nm(q):
    if q.startswith('"Unk'):
        r=int(re.search(r'0x([0-9a-f]+)',q[::1].split('+')[-1] if '+' in q else q)[1],16)-0x7fff96fd0000; return 'title %x'%r if 0<=r<0x7800000 else q[-24:]
    for _ in range(5): q=re.sub(r'<[^<>]*>','',q)
    return q.replace('larp-134-v6.exe!','').replace('hustler_pc::','')[-62:]
N=[nm(q) for q in F]; inm=[bool(M.search(q)) for q in F]; T=C.Counter(); I=C.Counter(); one=C.Counter(); tot=0
for k in D['sm']:
    if not A<=k[0]-t0<B: continue
    v=st.get(k)
    if not v or not inm[v[0]]: continue
    tot+=1; I[N[v[0]]]+=1; i=0
    while i<len(v) and inm[i and v[i] or v[0]]: i+=1
    o=[N[x] for x in v[i:i+lv]]; T[' < '.join(o)]+=1; one[o[0] if o else '-']+=1
print('%.2f ms a frame'%(tot/n)); print('innermost:'); [print('  %6.2f  %s'%(c/n,k)) for k,c in I.most_common(18)]
print('called by:'); [print('  %6.2f  %s'%(c/n,k)) for k,c in one.most_common(rows)]
print('with those above:'); [print('  %6.2f  %s'%(c/n,k)) for k,c in T.most_common(rows)]
