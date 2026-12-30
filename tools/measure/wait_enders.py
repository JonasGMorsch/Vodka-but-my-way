# for each place a thread sleeps at: which thread ended the sleep and what that one was doing around then (its samples within 0.4 ms before). usage: wait_enders.py <pkl> <fps> <tid> [from] [to] [rows]
import pickle,sys,bisect,collections as C
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); x=int(sys.argv[3]); A,B=float(sys.argv[4])*1e6,float(sys.argv[5])*1e6; rows=int(sys.argv[6]) if len(sys.argv)>6 else 12; F,st,N=D['F'],D['st'],D['names']; n=(B-A)/1e6*fps
def q(s,k=6):
    r=[F[i].replace('larp-134-v6.exe!','') for i in s]; r=[('t%x'%(int(f.split('0x')[-1],16)-0x7fff96fd0000) if f.startswith('"Unk') else f.split('!')[-1][-38:]) for f in r if not any(m in f for m in ('ntoskrnl','toskrnl','ntdll','KernelBase','win32u','kernel32','placement'))]
    return r
e=sorted([(t,1) for t,a,b,c,w in D['cs'] if a==x and A<=t<=B]+[(t,0) for t,a,b,c,w in D['cs'] if b==x and A<=t<=B])
rd=sorted((r[0],r[1]) for r in D['rd'] if r[2]==x); rt=[r[0] for r in rd]; at=C.defaultdict(list)
for (t,y),s in st.items(): at[y].append(t)
for v in at.values(): v.sort()
W=C.Counter(); K=C.Counter(); E=C.defaultdict(C.Counter)
for (t,i),(u,j) in zip(e,e[1:]):
    if i or not j: continue
    k=' < '.join(q(st.get((u,x)) or ())[:7]); W[k]+=u-t; K[k]+=1
    p=bisect.bisect_right(rt,u+3)-1
    if p<0 or rt[p]<t: E[k]['nobody seen']+=u-t; continue
    who=rd[p][1]; v=at.get(who,[]); z=bisect.bisect_right(v,rt[p])-1; s=st.get((v[z],who)) if z>=0 and rt[p]-v[z]<400 else None
    E[k][(N.get(who,'other process/idle') if N.get(who)!='Unknown' else 'game thread')+' %d: '%who+(' < '.join(q(s)[:5]) if s else '?')]+=u-t
for k,v in W.most_common(rows):
    print('%6.2f ms, %4.1f times: %s'%(v/1000/n,K[k]/n,k))
    for a,b in E[k].most_common(4): print('         %5.2f  %s'%(b/1000/n,a[:200]))
