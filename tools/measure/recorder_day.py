# when in the frame each recorder works: how long, and gaps, against the render thread's waits. usage: recorder_day.py <pkl> <fps> [from] [to]
import pickle,sys,collections as C
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); A,B=[float(v)*1e6 for v in (sys.argv[3:5] or ('5','12'))]; F,st,N=D['F'],D['st'],D['names']; n=(B-A)/1e6*fps
rec={i for i,f in enumerate(F) if 'Recorder::' in f or 'hooks::draw' in f}; r=C.Counter(y for (t,y),s in st.items() if A<=t<=B and any(i in rec for i in s)); recs=[y for y,k in r.most_common(8)]
E=sorted((t,a,b) for t,a,b,c,_ in D['cs'] if A<=t<=B); on=set(); last=A; H=C.Counter(); own=C.Counter()
for t,a,b in E:
    k=len(on); H[k]+=t-last
    for y in on: own[y]+=t-last
    last=t; on.discard(b)
    if a in recs: on.add(a)
print('recorders at once, ms a frame:',' '.join('%d:%.1f'%(k,H[k]/1000/n) for k in sorted(H))); print('each, ms a frame:',[round(own[y]/1000/n,1) for y in recs],'together %.1f'%(sum(own.values())/1000/n))
