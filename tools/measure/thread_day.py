# what one thread does with a frame: runs, and sleeps by the title's place it sleeps at. usage: thread_day.py <pkl> <fps> <tid> [from] [to] [rows]
import pickle,sys,collections as C
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); x=int(sys.argv[3]); A,B=[float(v)*1e6 for v in (sys.argv[4:6] or ('5','12'))]; rows=int(sys.argv[6]) if len(sys.argv)>6 else 14; F,st,N=D['F'],D['st'],D['names']; n=(B-A)/1e6*fps
e=sorted([(t,1) for t,a,b,c,w in D['cs'] if a==x and A<=t<=B]+[(t,0) for t,a,b,c,w in D['cs'] if b==x and A<=t<=B]); run=0; W=C.Counter(); K=C.Counter()
for (t,i),(u,j) in zip(e,e[1:]):
    if i and not j: run+=u-t
    if not i and j:
        s=st.get((u,x)) or (); q=[F[k].replace('larp-134-v6.exe!','') for k in s]; q=[('t%x'%(int(f.split('0x')[-1],16)-0x7fff96fd0000) if f.startswith('"Unk') else f.split('!')[-1][:34]) for f in q if not any(m in f for m in ('ntoskrnl','toskrnl','ntdll','KernelBase','win32u'))]
        k=' < '.join(q[:6]); W[k]+=u-t; K[k]+=1
print(N.get(x),x,'runs %.2f ms a frame, sleeps %.2f'%(run/1000/n,sum(W.values())/1000/n))
for k,v in W.most_common(rows): print('  %6.2f ms, %5.1f times: %s'%(v/1000/n,K[k]/n,k[:200]))
