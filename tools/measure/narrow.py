# the frame's narrow stretches: when few game threads run, who runs then, and what they do. usage: narrow.py <pkl> [from s] [to s] [narrow=6]
import pickle,sys,collections as C
D=pickle.load(open(sys.argv[1],'rb')); cs,names,F=D['cs'],D['names'],D['F']; t0=min(c[0] for c in cs); a,b=[t0+float(x)*1e6 for x in (sys.argv[2:4] or ('4','13'))]; lim=int(sys.argv[4]) if len(sys.argv)>4 else 6
cs=sorted(c for c in cs if a<=c[0]<b); T=cs[-1][0]-cs[0][0]; on={}; last=cs[0][0]; w=C.Counter(); who=C.Counter(); spans=[]; start=None
for t,new,old,cpu,st in cs:
    d=t-last; r=[x for x in on.values() if x in names]
    w[len(r)]+=d
    if len(r)<=lim:
        if start is None: start=last
        for x in r: who[x]+=d
    elif start is not None: spans.append((last-start,start)); start=None
    on[cpu]=new; last=t
nar=sum(v for k,v in w.items() if k<=lim); print('narrow (<=%d game threads): %.0f%% of the time, %.1f ms a frame; stretches over 1 ms: %.1f a frame'%(lim,100*nar/T,nar/1000/(T/1e6*34),sum(s>1000 for s,_ in spans)/(T/1e6*34)))
print('running then, % of that time:',[(names.get(x) if names.get(x)!='Unknown' else 'thread %d'%x,round(100*v/nar)) for x,v in who.most_common(12)])
print('game threads at once, % of the time:',' '.join(f'{k}:{100*w[k]/T:.0f}' for k in sorted(w)))
busy=C.Counter(); on={}
for t,new,old,cpu,st in cs:
    if cpu in on and on[cpu][0] in names: busy[on[cpu][0]]+=t-on[cpu][1]
    on[cpu]=(new,t)
print('busiest threads, % of one thread:',[(names[x] if names[x]!='Unknown' else 'thread %d'%x,round(100*v/T)) for x,v in busy.most_common(34)])
