"""What one thread waits for (12/24): each time it is off a processor, by the thread that woke it and the code it waited in.
usage: py -3.11 -I thread_waits.py <pack.pkl> <image base hex> <tid> [<tid> ...]   (ms per frame; frames = the XeSS presenter marks as in critical_path.py)"""
import sys,pickle,bisect,collections,re
D=pickle.load(open(sys.argv[1],'rb')); base=int(sys.argv[2],16); W=[int(x) for x in sys.argv[3:]]; F=D['F']; N=D['names']; st=D['st']
fps=36.0; T0=D['cs'][0][0]; T1=D['cs'][-1][0]; fr=(T1-T0)/1e6*fps
SYS=('ntoskrnl','ntdll','KernelBase','kernel32','win32u','hal')
def nm(f):
    if '"Unknown"!0x' in f or 'larp-image' in f:
        a=int(f.split('!0x')[1],16) if '!0x' in f else 0; return 'T:%x'%(a-base) if 0<=a-base<0xc000000 else f[-30:]
    f=re.sub(r'<[^<>]*>','',f.replace('larp-134-v6.exe!','')); return f[-44:]
rd=collections.defaultdict(list)
for t,who,whom,ours in D['rd']: rd[whom].append((t,who if ours else 0))
g=lambda t:(re.sub(r'[\s_#:-]*\d+$','',N.get(t,'')) if N.get(t,'Unknown') not in ('Unknown','') else 'game %d'%t) if t else 'Windows/GPU/timer'
on={}; off={}; R=collections.Counter(); A=collections.defaultdict(collections.Counter); B=collections.defaultdict(collections.Counter); n=collections.Counter(); L=collections.defaultdict(list)
S=set(W)
for t,new,old,cpu,why in D['cs']:
    if old in S:
        if old in on: R[old]+=t-on.pop(old)
        off[old]=t
    if new in S:
        on[new]=t
        if new in off:
            o=off.pop(new); r=rd[new]; i=bisect.bisect_right(r,(t,1<<40))-1; who=g(r[i][1]) if i>=0 and r[i][0]>=o else 'preempted'
            v=[nm(F[k]) for k in st.get((t,new),()) if not F[k].startswith(SYS)][:7]
            A[new][who]+=t-o; B[new][' < '.join(v) or '?']+=t-o; n[(new,' < '.join(v) or '?')]+=1; L[new].append(t-o)
for w in W:
    s=T1-T0; print('\n== %d %s: runs %.1f ms, waits %.1f ms a frame'%(w,N.get(w),R[w]/1e3/fr,sum(L[w])/1e3/fr)); q=sorted(L[w]); tot=sum(q)
    print('   waits longer than 100 us hold %.0f%%, longer than 1 ms %.0f%%'%(100*sum(x for x in q if x>100)/tot,100*sum(x for x in q if x>1000)/tot))
    print('  woken by:'); [print('   %6.2f  %s'%(v/1e3/fr,k)) for k,v in A[w].most_common(10)]
    print('  waited in (innermost first):'); [print('   %6.2f  %5.1f/frame  %s'%(v/1e3/fr,n[(w,k)]/fr,k[:230])) for k,v in B[w].most_common(9)]
