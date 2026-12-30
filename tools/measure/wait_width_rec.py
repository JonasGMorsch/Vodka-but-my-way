# how many job workers and recorders run while the main thread sleeps at each of its places, in the order of the frame. usage: wait_width.py <pkl> <fps> <main tid> [from] [to]
import pickle,sys,bisect,collections as C
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); x=int(sys.argv[3]); A,B=float(sys.argv[4])*1e6,float(sys.argv[5])*1e6; F,st,N=D['F'],D['st'],D['names']; n=(B-A)/1e6*fps
job={i for i,f in enumerate(F) if f.endswith('0x00007fff991ec3c2')}; assert job
w=C.Counter(y for (t,y),s in st.items() if A<=t<=B and any(i in job for i in s[:8])); workers={y for y,k in w.items() if k>50}
rec={i for i,f in enumerate(F) if 'Recorder::' in f or 'hooks::draw' in f}; r=C.Counter(y for (t,y),s in st.items() if A<=t<=B and any(i in rec for i in s)); recs={y for y,k in r.items() if k>150}-workers
print(len(workers),'job workers,',len(recs),'recorders')
E=[(t,a,b,c) for t,a,b,c,_ in D['cs'] if A<=t<=B]; E.sort(); on={}; last=A; tl=[]   # (from, to, workers running, recorders running, shared workers)
for t,a,b,c in E:
    if t>last:
        run={v:k for k,v in on.items()}; k=[y for y in on.values() if y in workers]; q=sum(1 for y in k if on.get(run[y]^1,0)); tl.append((last,t,len(k),sum(y in recs for y in on.values()),q)); last=t
    on[c]=a
tl=[(a,b,r_,w_,q_) for a,b,w_,r_,q_ in tl]; ts=[z[0] for z in tl]   # recorders in the workers' place
def q(s):
    o=[F[i] for i in s]; return ' < '.join('t%x'%(int(f.split('0x')[-1],16)-0x7fff96fd0000) for f in o if f.startswith('"Unk'))
e=sorted([(t,1) for t,a,b,c,_ in D['cs'] if a==x and A<=t<=B]+[(t,0) for t,a,b,c,_ in D['cs'] if b==x and A<=t<=B]); G={}; order=[]
turn=None
for (t,i),(u,j) in zip(e,e[1:]):
    if i or not j: continue
    k=q((st.get((u,x)) or ())[:14]).split(' < '); k=' < '.join(k[:4])
    if k.startswith('t56a0d < t23cf4dc'): turn=u
    g=G.setdefault(k,[0,0,0,0,0,C.Counter(),0,0]); g[0]+=u-t; g[1]+=1
    if turn: g[6]+=t-turn; g[7]+=1
    z=bisect.bisect_right(ts,t)-1
    while z<len(tl) and tl[z][0]<u:
        d=min(u,tl[z][1])-max(t,tl[z][0])
        if d>0: g[2]+=d*tl[z][2]; g[3]+=d*tl[z][3]; g[4]+=d*tl[z][4]; g[5][min(tl[z][2],13)]+=d
        z+=1
print(' ms/frame  times  workers  recorders  of the workers beside a busy one  | %% of the wait with <=2 / 3-6 / 7-10 / 11+ workers')
for k,g in sorted(G.items(),key=lambda z:-z[1][0])[:16]:
    d=max(1,g[0]); h=g[5]; s=lambda a,b:100*sum(v for c,v in h.items() if a<=c<=b)/d
    print('%7.2f %6.1f %8.1f %9.1f %8.0f%%   | %3.0f / %3.0f / %3.0f / %3.0f   %s'%(g[0]/1000/n,g[1]/n,g[2]/d,g[3]/d,100*g[4]/max(1,g[2]),s(0,2),s(3,6),s(7,10),s(11,99),k))
T=sum(g[0] for g in G.values()); print('all: %.2f ms, workers %.1f, recorders %.1f'%(T/1000/n,sum(g[2] for g in G.values())/T,sum(g[3] for g in G.values())/T))
H=C.Counter()
for g in G.values(): H.update(g[5])
print('ms a frame of its waits by workers running:',' '.join('%d:%.1f'%(c,H[c]/1000/n) for c in sorted(H)))
