"""12/27: what recording costs, by our functions: own time (innermost frame) and time with all they call as far as the six kept frames reach. usage: rec_cost.py <pack.pkl> [rows]"""
import sys,pickle,re,collections as C
D=pickle.load(open(sys.argv[1],'rb')); F,st=D['F'],D['st']; rows=int(sys.argv[2]) if len(sys.argv)>2 else 40
def sh(f):
    q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return re.sub(r'(hustler_pc|vodka|larp_\w+)::(render::)?','',f.replace('larp-134-v6.exe!',''))[-64:]
G=[sh(f) for f in F]; own=C.Counter();inc=C.Counter();led=C.Counter();mod=C.Counter();n=0; ex=[('lpt_exec_task' in f) for f in F]; depth=C.Counter()
for t,x in D['sm']:
    s=st.get((t,x))
    if not s or not any(ex[i] for i in s): continue
    n+=1; g=[G[i] for i in s]; own[g[0]]+=1
    for f in set(g): inc[f]+=1
    m=F[s[0]].split('!')[0]; mod[m if m!='"Unknown"' else 'title']+=1
    o=next((q for q,i in zip(g,s) if F[i].startswith('larp-134')),None); led[o or 'title alone']+=1
sec=(D['cs'][-1][0]-D['cs'][0][0])/1e6; fr=float(sys.argv[3]) if len(sys.argv)>3 else 31.5; k=1/sec/fr
print('%.1f ms of recording a frame; '%(n*k),[(a,round(v*k,1)) for a,v in mod.most_common(8)])
print('innermost function of ours (with Windows, the driver and memory under it), ms a frame | own | with all it calls')
for f,v in led.most_common(rows): print('  %6.2f %6.2f %6.2f  %s'%(v*k,own[f]*k,inc[f]*k,f))
