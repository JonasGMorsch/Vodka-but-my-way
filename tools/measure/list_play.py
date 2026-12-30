"""12/27: what the frames would be if lists went to the card sooner, with the title's own wait in it: the recording of a frame begins when the title is ready AND the card is through with the second
batch of the frame before; all its times move with that. usage: list_play.py <file of single frames>"""
import sys,io,contextlib,bisect,numpy as np
src=open(__file__.replace('list_play.py','list_life.py'),encoding='utf8').read().split("def play(")[0]
with contextlib.redirect_stdout(io.StringIO()): exec(src)
raw0=sorted(x[4] for x in L)[0]; S={}
base=L[0][1]/1e3
for l in open(sys.argv[1],errors='replace'):
    p=l.split()
    if l[0]=='S' and len(p)==8: S[int(p[1])]=(float(p[7])/1e3-base,float(p[2]))
frames=[];cur=None
for i,f in enumerate(F):
    if cur is None or f!=cur[0]:
        if cur: frames.append(cur)
        cur=[f,i,i]
    cur[2]=i
frames.append(cur); seen={}; fr2=[]
for f,a,b in frames:
    if b-a>40: fr2.append((f,a,b))
LAPS=[tuple(map(int,x.split('-'))) for q in sys.argv if q.startswith('--laps=') for x in q[7:].split(',')]
inlap=(lambda f:any(u<=f<=v for u,v in LAPS)) if LAPS else (lambda f:True)
print(len(fr2),'frames; of them with a sleep:',sum(f+1 in S or f in S for f,_,_ in fr2))
def play(avail,floor=None,cpu=1.0,card=1.0):
    """avail: when each list is there by the measured clock; cpu: how long the title takes from its start, against measured"""
    t=None;shift=0;ends=[];dry=0;prevb=None;sim_to={}
    for f,a,b in fr2:
        s=S.get(f)
        if s and prevb is not None:
            ready=s[0]-s[1]+shift; k=bisect.bisect_right(to[prevb[0]:prevb[1]+1],s[0]+.05)-1
            if k>=0:
                lag=max(0,s[0]-to[prevb[0]+k]); shift=max(ready,sim_to[prevb[0]+k]+min(lag,1.0))-s[0]
        ref=s[0] if s else beg[a]
        for i in range(a,b+1):
            at=ref+shift+(avail[i]-ref)*(cpu if avail[i]>ref else 1)
            if t is None: t=at
            st=max(t+inh[i],at); dry+=(st-t-inh[i])*inlap(f); t=st+dur[i]*card
            if floor is not None: t=max(t,ref+shift+(floor[i]-ref)*(cpu if floor[i]>ref else 1))
            sim_to[i]=t
        ends.append(t); prevb=(a,b)
    okk=np.array([inlap(f) for f,_,_ in fr2])[1:]; d=np.diff(ends)[okk]; d=d[(d>10)&(d<80)]; q=np.sort(d); k=max(1,len(q)//100)
    return '%.2f fps, 1%% low %.1f, 0.1%% %.1f, over 35 ms %.1f%%; card dry %.2f ms a frame'%(1000/d.mean(),1000/q[-k:].mean(),1000/q[-max(1,len(q)//1000):].mean(),100*(d>35).mean(),dry/len(ends))
now=han+.1; io_=np.minimum(inorder+.15,now)
d=np.diff([to[b] for _,_,b in fr2])[np.array([inlap(f) for f,_,_ in fr2])[1:]]; d=d[(d>10)&(d<80)]; q=np.sort(d); k=len(q)//100; print('measured:                %.2f fps, 1%% low %.1f, 0.1%% %.1f, over 35 ms %.1f%%'%(1000/d.mean(),1000/q[-k:].mean(),1000/q[-max(1,len(q)//1000):].mean(),100*(d>35).mean()))
print('played as it was:       ',play(now)); print('in order once closed:   ',play(io_)); st=np.minimum(np.maximum(prev,beg)+.5,io_); print('streamed too:           ',play(st,np.minimum(clo,han)+.1)); print('never late:             ',play(np.minimum(now,beg-50)))
if '--more' in sys.argv:
    for c in (.9,.8): print('title %d%% faster:        '%(100-100*c),play(now,cpu=c),'\n   and in order:        ',play(io_,cpu=c))
    for c in (.95,.9): print('card %d%% faster:         '%(100-100*c),play(now,card=c),'\n   and in order:        ',play(io_,card=c))
if '--what' in sys.argv:
    # which part of the title's time: until the first list is begun (preparation), and the recording itself
    first={f:min(beg[a+k] for k in range(0,b-a+1) if beg[a+k]>beg[a]-1) for f,a,b in fr2}
    def changed(prep=0.,rec=1.0,tail=None):
        """prep: ms the title begins recording sooner; rec: recording's length; tail: longest a single list may take to record"""
        v=now.copy()
        for f,a,b in fr2:
            o=beg[a:b+1].min(); h=now[a:b+1]; new=o+(h-o)*rec-prep
            if tail is not None:
                # what the slowest lists take beyond the limit is taken off the groups that wait for them
                over=np.maximum(0,(clo[a:b+1]-beg[a:b+1])-tail); g=np.zeros(b-a+1)
                for q in range(b-a+1):
                    m=np.abs(h-h[q])<.6; w=np.argmax(np.where(m,clo[a:b+1],-1e18)); c2=np.sort(np.where(m,clo[a:b+1]-over,-1e18))[-1]; g[q]=max(0,clo[a+w]-c2)
                new=np.maximum(new-g,beg[a:b+1]-prep)
            v[a:b+1]=new
        return v
    for card in (1.0,.9):
        print('== card %d%% faster'%(100-100*card))
        for name,av in (('as it is',now),('prep 2 ms shorter',changed(prep=2)),('prep 4 ms shorter',changed(prep=4)),('recording 15% shorter',changed(rec=.85)),('no list over 4 ms',changed(tail=4)),('no list over 2 ms',changed(tail=2)),('4 ms + prep 2',changed(prep=2,tail=4)),('never late',np.minimum(now,beg-50))): print('  %-24s'%name,play(av,card=card))
    gl=np.array([dur[a:b+1].sum()+inh[a:b+1].sum() for _,a,b in fr2]); e=np.array([to[b] for _,_,b in fr2]); d=np.r_[30,np.diff(e)]; ok=(d>10)&(d<80); s=np.argsort(-np.where(ok,d,0))[:ok.sum()//100]
    print('slowest 1%%: %.1f ms, the card works %.1f of it (usual %.1f of %.1f)'%(d[s].mean(),gl[s].mean(),np.median(gl[ok]),np.median(d[ok]))); print('  each (length, work):',' '.join('%.0f/%.0f'%(d[i],gl[i]) for i in s))
if '--start' in sys.argv:
    def start(sooner,cpu=1.0,card=1.0):
        t=None;shift=0;ends=[];prevb=None;sim={};dry=0;lat=[];slept=[]
        for f,a,b in fr2:
            s=S.get(f)
            if s and prevb is not None:
                ready=s[0]-s[1]+shift; k=bisect.bisect_right(to[prevb[0]:prevb[1]+1],s[0]+.05)-1
                if k>=0: go=max(ready,sim[prevb[0]+k]+min(max(0,s[0]-to[prevb[0]+k]),1.0)-sooner); shift=go-s[0]; slept.append(go-ready)
            ref=s[0] if s else beg[a]
            for i in range(a,b+1):
                at=ref+shift+(now[i]-ref)*(cpu if now[i]>ref else 1)
                if t is None: t=at
                st=max(t+inh[i],at); dry+=(st-t-inh[i])*inlap(f); t=st+dur[i]*card; sim[i]=t
            ends.append(t); prevb=(a,b); lat.append(t-(ref+shift))
        okk=np.array([inlap(f) for f,_,_ in fr2])[1:]; d=np.diff(ends)[okk]; d=d[(d>10)&(d<80)]; q=np.sort(d); k=max(1,len(q)//100)
        return '%.2f fps, 1%% low %.1f, 0.1%% %.1f; card dry %.2f ms; start to end of the frame %.1f ms; still sleeps %.1f ms'%(1000/d.mean(),1000/q[-k:].mean(),1000/q[-max(1,len(q)//1000):].mean(),dry/len(ends),np.mean(lat),np.mean(slept))
    for card in (1.0,.9):
        print('== card %d%% faster'%(100-100*card)); [print('  title starts %d ms sooner: '%x,start(x,card=card)) for x in (0,2,4,6,10,15)]
