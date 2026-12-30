"""What the processor does while the card's main queue has nothing to do (12/26): for every hole the chain is walked back from the hand-in that ended it.
usage: idle_chain.py <dxg.gz> <pack.pkl> <A s> <B s> [least ms of a hole=0.5] [rows=40]     (window inside both files)
Every ms of a hole is booked once: to what ran on the chain (outermost named function of ours > innermost; the title's by address), or to why it waited."""
import sys,gzip,pickle,re,bisect,collections as C
A,B=float(sys.argv[3])*1e6,float(sys.argv[4])*1e6; least=float(sys.argv[5])*1e3 if len(sys.argv)>5 else 500; rows=int(sys.argv[6]) if len(sys.argv)>6 else 40
sent=C.defaultdict(list);run=C.defaultdict(list);open_={};pres=0;game=set()
for l in gzip.open(sys.argv[1],'rt',encoding='utf-8',errors='replace'):
    h=l[:60]
    if 'QueuePacket/win:' not in h or 'Paging' in h or 'Unwait' in h: continue
    p=[x.strip() for x in l.rstrip().split(',')]
    if len(p)<11 or not p[1].isdigit(): continue
    t,k,a=int(p[1]),p[0].split(':')[-1],p[9:]
    if 'Present' in h: pres+=k=='Start' and 'larp' in p[2] and A<=t<B; continue
    if k=='Start':
        if 'larp' in p[2]: game.add(a[0]); sent[a[0]].append((t,int(p[3]) if p[3].isdigit() else 0,a[2]))
    elif k=='Info' and a[1] in('0','3'): open_.setdefault((a[0],a[2]),t)   # (the first time: a packet cut off by a present is given out again)
    elif k=='Stop':
        i=open_.pop((a[0],a[2]),None)
        if i is not None: run[a[0]].append((i,t))
main=max((q for q in run if q in game),key=lambda q:sum(b-a for a,b in run[q])); m=[]
for a,b in sorted(run[main]):
    if m and a<=m[-1][1]: m[-1][1]=max(m[-1][1],b)
    else: m.append([a,b])
holes=[(x[1],y[0]) for x,y in zip(m,m[1:]) if y[0]-x[1]>=least and x[1]>=A and y[0]<B]; n=pres/2
del open_
D=pickle.load(open(sys.argv[2],'rb')); F,st,N=D['F'],D['st'],D['names']; sw=C.defaultdict(list); rd=C.defaultdict(list); sm=C.defaultdict(list)
for t,new,old,cpu,why in D['cs']:
    if A-1e5<=t<=B+1e4: sw[new].append((t,1,None)); sw[old].append((t,0,why))
for r in D['rd']:
    if A-1e5<=r[0]<=B+1e4: rd[r[2]].append((r[0],r[1],r[3]))
for t,x in D['sm']:
    if A-1e5<=t<=B+1e4: sm[x].append(t)
T={k:[e[0] for e in v] for k,v in sw.items()}; R={k:[e[0] for e in v] for k,v in rd.items()}
def short(f):
    f=f.replace('larp-134-v6.exe!',''); q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return re.sub(r'^(hustler_pc|vodka|larp_\w+)::(render::)?','',f)[-56:]
S=[short(f) for f in F]; TI=[f.startswith('"Unknown"') for f in F]
SKIP=re.compile(r'^\w[\w.]*\.(dll|DLL)!|KernelBase|^std|sys::|^core::|^alloc::|\.sys!|krnl\.exe!|^l\.exe!|xe!Ki|ntoskrnl|placement::title_start|lpt_exec_task|panic|closure|FnOnce|LocalKey|small_cuts::run_jobs|kernel32')
def label(s):
    named=[S[i] for i in s if not TI[i] and not SKIP.search(S[i])]
    if named: return named[-1]+' > '+named[0]
    ti=[F[i].split('0x')[-1][-9:] for i in s if TI[i]]
    return 'title '+' < '.join(ti[:1]+ti[-4:-1]) if ti else 'other'
book=C.Counter(); who=C.Counter(); wt=C.Counter(); tot=0; outer=C.Counter(); lens=[]
for a,b in holes:
    tot+=b-a; lens.append(b-a); s=sent[main]; i=bisect.bisect_right(s,(b+30,1<<40,''))-1
    if i<0: continue
    t,x,_=s[i]; t=min(t,b); wt['handed in, not begun']+=b-t; g=0
    if t<a: continue
    while t>a and g<400:
        g+=1; e=sw[x]; j=bisect.bisect_left(T.get(x,[]),t)-1
        if j<0: wt['?']+=t-a; break
        at,isin,why=e[j]
        if isin:
            lo=max(at,a); v=sm[x]; k=v[bisect.bisect_left(v,lo):bisect.bisect_right(v,t)]; who[x]+=t-lo
            if k:
                for q in k: l=label(st.get((q,x)) or ()); book[l]+=(t-lo)/len(k); outer[l.split(' > ')[0] if not l.startswith('title') else 'title: '+l.split(' < ')[-1]]+=(t-lo)/len(k)
            else: book['(short, no sample) '+(N.get(x) or '?')]+=t-lo
            if at<=a: break
            z=j-1
            while z>=0 and e[z][1]: z-=1
            if z<0: break
            off,_,why=e[z]; ra=R.get(x,[]); q=bisect.bisect_right(ra,at+5)-1
            if why=='Waiting' and q>=0 and ra[q]>=off:
                rt,wk,dpc=rd[x][q]; wt['ready, not on a core yet']+=at-max(rt,a); sl=st.get((at,x)) or (); w=label(sl)
                if dpc or wk in(0,x) or wk not in N: wt['woken by the card or a timer: '+w]+=max(0,rt-max(off,a)); t=off
                else: t,x=rt,wk
            else: wt['taken off its core']+=at-max(off,a); t=off
        else: t=at
sh=lambda v:f'{v/1e3/n:6.2f}'
lens.sort(); print(f'{n:.0f} real frames of {(B-A)/1e3/n:.1f} ms; {len(holes)/n:.2f} holes a frame over {least/1e3} ms, {sh(tot)} ms a frame; half of them longer than {lens[len(lens)//2]/1e3:.1f} ms')
print('ms a real frame, waits:'); [print(sh(v),k[:150]) for k,v in wt.most_common(12)]
print('by thread:',', '.join(f'{N.get(k)} {k}: {sh(v).strip()}' for k,v in who.most_common(14)))
print('by the outermost:'); [print(sh(v),k) for k,v in outer.most_common(30)]
print('all:'); [print(sh(v),k[:170]) for k,v in book.most_common(rows)]
