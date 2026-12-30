"""The one chain of work a frame hangs on, added up over a whole window (12/26): from a thread at B back to A through whoever woke each sleeper.
usage: chain_map.py <pack.pkl> <tid the walk starts on> <A s> <B s> <real fps> [rows]
Prints ms of the chain a real frame: by thread, by what ran (outermost and innermost named function, and the title's own by its caller's address), waits."""
import sys,pickle,re,bisect,collections as C
D=pickle.load(open(sys.argv[1],'rb')); tid=int(sys.argv[2]); A,B=float(sys.argv[3])*1e6,float(sys.argv[4])*1e6; n=(B-A)/1e6*float(sys.argv[5]); rows=int(sys.argv[6]) if len(sys.argv)>6 else 40
F,st,N=D['F'],D['st'],D['names']; sw=C.defaultdict(list); rd=C.defaultdict(list); sm=C.defaultdict(list)
for t,new,old,cpu,why in D['cs']:
    if A-3e5<=t<=B+1e4: sw[new].append((t,1,None)); sw[old].append((t,0,why))
for r in D['rd']:
    if A-3e5<=r[0]<=B+1e4: rd[r[2]].append((r[0],r[1]))
for t,x in D['sm']:
    if A-3e5<=t<=B+1e4: sm[x].append(t)
times={k:[e[0] for e in v] for k,v in sw.items()}; rtimes={k:[e[0] for e in v] for k,v in rd.items()}
def short(f):
    f=f.replace('larp-134-v6.exe!',''); q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return re.sub(r'^(hustler_pc|vodka|larp_\w+)::(render::)?','',f)[-52:]
S=[short(f) for f in F]; TI=[f.startswith('"Unknown"') for f in F]
SKIP=re.compile(r'KernelBase|KERNELBASE|^std|sys::|^core::|^alloc::|ntoskrnl|ntdll|placement::title_start|lpt_exec_task|panic|closure|FnOnce|LocalKey|vcruntime|small_cuts::run_jobs')
def label(s):
    named=[S[i] for i in s if not TI[i] and not SKIP.search(S[i])]
    if named: return (named[-1], named[0])
    ti=[F[i].split('0x')[-1] for i in s if TI[i]]
    return ('title', ti[min(2,len(ti)-1)][-9:] if ti else '?')
t=B; x=tid; g=0; th=C.Counter(); lab=C.Counter(); thlab=C.Counter(); waits=C.Counter(); hops=0; J=C.Counter(); JT=C.Counter(); root=C.Counter()
while t>A and g<400000:
    g+=1; e=sw[x]; i=bisect.bisect_left(times.get(x,[]),t)-1
    if i<0: waits['trace begins']+=t-A; break
    at,isin,why=e[i]
    if not isin: t=at if at<t else t-1; 
    if not isin:
        # asleep at t: treat as just before it came in
        j=i; off=at
        waits['off at the start of a step']+=0; continue
    lo=max(at,A); th[x]+=t-lo; v=sm[x]; a,b=bisect.bisect_left(v,lo),bisect.bisect_right(v,t)
    k=v[a:b]
    if k:
        for q in k:
            s=st.get((q,x)) or (); l=label(s); lab[l]+=(t-lo)/len(k); thlab[(x,l[0])]+=(t-lo)/len(k)
    else: lab[('short stretches without a sample','')]+=t-lo
    if at<=A: break
    j=i-1
    while j>=0 and e[j][1]: j-=1
    if j<0: break
    off,_,why=e[j]
    ra=rtimes.get(x,[]); p=bisect.bisect_right(ra,at+5)-1
    if why=='Waiting' and p>=0 and ra[p]>=off:
        rt,who=rd[x][p]; waits['ready, but not on a core yet']+=at-rt; hops+=1; s=st.get((at,x)) or ()
        if who in(0,x) or who not in N: waits['card, timer or another process: '+' < '.join(z for z in [S[i] for i in s if not SKIP.search(S[i])][:3])[:130]]+=rt-max(off,A); t=off
        else:
            J[(N.get(x,'?'),' < '.join(F[i].replace('larp-134-v6.exe!','')[:40] for i in s if not re.search('toskrnl|ntoskrnl|ntdll|win32u|KernelBase',F[i]))[:150],N.get(who,'?')+' %d'%who)]+=1; t=rt; x=who
    else: waits['taken off its core ('+str(why)+')']+=at-max(off,A); t=off
sh=lambda v:f'{v/1e3/n:6.2f}'
print(f'{(B-A)/1e3/n:.1f} ms a real frame; {hops/n:.0f} hand-overs a frame; the chain runs {sum(th.values())/1e3/n:.1f} ms of it')
print('waits:'); [print(sh(v),k) for k,v in waits.most_common(12)]
print('by thread:'); [print(sh(v),N.get(k,"?"),k,'  '+'; '.join(f'{a} {sh(b).strip()}' for (z,a),b in thlab.most_common(4000) if z==k and b/1e3/n>.15)[:260]) for k,v in th.most_common(16)]
print('by what ran (outermost, innermost):'); [print(sh(v),' > '.join(k)) for k,v in lab.most_common(rows)]
o=C.Counter(); [o.update({k[0]:v}) for k,v in lab.items()]; print('by the outermost alone:'); [print(sh(v),k) for k,v in o.most_common(22)]

print('jumps:')
for k,v in J.most_common(40): print('%5.2f a frame  %s'%(v/n,' | '.join(k)))
