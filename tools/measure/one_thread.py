"""12/27: when does one thread run longest without a break, and under what. usage: one_thread.py <pack> <regex of a module or function> """
import sys,pickle,re,collections as C
D=pickle.load(open(sys.argv[1],'rb')); F,st=D['F'],D['st']; ids={i for i,f in enumerate(F) if re.search(sys.argv[2],f)}; t=C.defaultdict(C.Counter); tot=C.Counter()
for k in D['sm']:
    s=st.get(k)
    if s and any(x in ids for x in s): t[k[1]][int(k[0]//100000)]+=1; tot[k[1]]+=1
for tid,n in tot.most_common(8): print(D['names'].get(tid),tid,n,'ms in all; per 100 ms:',' '.join('%.1f:%d'%(w/10,c) for w,c in sorted(t[tid].items()))[:700])
