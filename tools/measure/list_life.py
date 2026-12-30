"""12/27: the life of each list (LARP_PC_RENDER_LISTS=1) and what the card would do if lists went to it sooner. A simple play: a list runs when the one before is through and it is there; its
length is as measured. usage: list_life.py <file of single frames>"""
import sys,collections as C,numpy as np
N={};L=[]
for l in open(sys.argv[1],errors='replace'):
    p=l.split()
    if l[0]=='K': N[p[1]]=l.rstrip('\n').split(' ',2)[2]
    elif l[0]=='L' and len(p)==11 and p[2]=='0': L.append((int(p[1]),*map(float,p[3:8]),p[8],p[9],p[10]))
NM={l.split()[0]:l.split(None,2)[2].strip() for l in open('@WORK@/victory-cache/shader-names.txt') if len(l.split())>2}
def nm(k):
    n=N.get(k,'?'); return NM.get(n[3:19],n)[:34] if n.startswith('cs=') else n[:34]
L.sort(key=lambda x:x[4]); n=max(x[0] for x in L); import os; L=[x for x in L if x[0]>int(os.environ.get('FROM',n//3)) and x[3]>x[1]-1e6]
A=np.array([x[1:6] for x in L])/1e3; A-=A[0,0]; beg,clo,han,fr,to=A.T; print(len(L),'lists,',len({x[0] for x in L}),'frames: %.1f a frame'%(len(L)/len({x[0] for x in L})))
print('closed to handed over (ms, 10/50/90%):',np.percentile(han-clo,[10,50,90]).round(1),'; begun to closed:',np.percentile(clo-beg,[10,50,90]).round(1),'; handed over to begun by the card:',np.percentile(fr-han,[1,5,10,50,90]).round(1))
F0=np.array([x[0] for x in L]); inorder=np.empty(len(L)); prev=np.zeros(len(L)); m0={}
for i in range(len(L)): prev[i]=m0.get(F0[i],-1e18); m0[F0[i]]=max(m0.get(F0[i],-1e18),min(clo[i],han[i])); inorder[i]=m0[F0[i]]
inorder=np.minimum(inorder,han); prev=np.minimum(prev,han); print('all before it closed too, to handed over: 10/50/90%%: %s'%np.percentile(han-inorder,[10,50,90]).round(1))
dur=np.maximum(0,np.minimum(to-fr,to-np.r_[0,np.maximum.accumulate(to)[:-1]])); F=np.array([x[0] for x in L])
gap0=np.maximum(0,fr-np.r_[fr[0],np.maximum.accumulate(to)[:-1]]); inh=np.where(gap0<1.2,gap0,0)
def play(avail,stream=None):
    t=0;end=np.zeros(len(L));dry=0
    for i in range(len(L)):
        s=max(t+inh[i],avail[i]); dry+=max(0,avail[i]-t-inh[i]) if i else 0; t=s+dur[i]
        if stream is not None: t=max(t,stream[i])
        end[i]=t
    last={}
    for i,f in enumerate(F): last[f]=end[i]
    d=np.diff([last[f] for f in sorted(last)]); d=d[(d>10)&(d<80)]; s=np.sort(d); k=max(1,len(s)//100)
    return 'frames %.2f ms, 1%% low %.1f fps, 0.1%% %.1f, over 35 ms %.1f%%; card dry %.2f ms a frame'%(d.mean(),1000/s[-k:].mean(),1000/s[-max(1,len(s)//1000):].mean(),100*(d>35).mean(),dry/len(last))
print('as measured:           ',play(fr)); print('as handed over:        ',play(han+.1)); print('in order, once closed: ',play(np.minimum(inorder+.15,han+.1)))
print('streamed while recorded:',play(np.minimum(np.maximum(prev,beg)+.5,han+.1),np.minimum(clo,han)+.15)); print('never late:            ',play(np.zeros(len(L))))
# the call groups of a usual frame
g=C.defaultdict(list)
for i in range(len(L)): g[F[i]].append(i)
sz=C.Counter(len(v) for v in g.values()); m=sz.most_common(1)[0][0]; G=[v for v in g.values() if len(v)==m]; print('most frames have',m,'lists; middle over',len(G),'of them, ms from the first list the card runs:')
for k in range(m):
    ii=[v[k] for v in G]; z=[fr[v[0]] for v in G]; q=lambda a:np.median([a[i]-b for i,b in zip(ii,z)])
    print('  %2d begun %6.1f closed %6.1f handed %6.1f card %6.1f to %5.1f  slack 5%%: %5.1f  thread %s  %s .. %s'%(k,q(beg),q(clo),q(han),q(fr),q(to),np.percentile([fr[i]-han[i] for i in ii],5),C.Counter(L[i][8] for i in ii).most_common(1)[0][0],nm(C.Counter(L[i][6] for i in ii).most_common(1)[0][0]),nm(C.Counter(L[i][7] for i in ii).most_common(1)[0][0])))
if '--late' in sys.argv:
    print('late moments: how long dry; the list: closed and handed over (ms from the start of the dry time); the latest closed of those before it; what follows it')
    pe=np.r_[0,np.maximum.accumulate(to)[:-1]]; I=[i for i in range(1,len(L)) if han[i]-pe[i]>1.0 and han[i]-pe[i]<40]
    pos=C.Counter(); save=[]
    ff=C.defaultdict(list)
    for i in range(len(L)): ff[F[i]].append(i)
    for i in I:
        k=i-ff[F[i]][0]; j=int(np.argmax(clo[ff[F[i]][0]:i])) if k else 0; grp=[q for q in range(i,min(i+45,len(L))) if abs(han[q]-han[i])<.6]; w=max(grp,key=lambda q:clo[q])
        save.append((han[i]-pe[i],clo[i]-pe[i],(clo[ff[F[i]][0]:i].max()-pe[i]) if k else -99,clo[w]-pe[i])); pos[k,nm(L[i][6]),'last of its group: %d %s'%(w-ff[F[i]][0],nm(L[w][6]))]+=1
    s=np.array(save); print(len(I),'late moments, handed over %.1f ms late; the list itself was closed at %.1f, all before it at %.1f, the last of its group at %.1f'%tuple(s.mean(0)))
    for k,v in pos.most_common(12): print('  ',v,*k)
    up=np.maximum(0,np.maximum(s[:,1],s[:,2])); print('late in all %.0f ms; if handed over once closed in order %.0f ms'%(s[:,0].sum(),up.sum()))
