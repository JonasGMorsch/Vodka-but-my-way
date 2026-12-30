"""Critical path (12/26): from a thread at time B back to A, through whoever woke each sleeper. Says what really held the frame.
usage: critical_path.py <pack.pkl> <tid> <A s> <B s> [least ms to print=0.4]"""
import sys,pickle,re,bisect,collections as C
D=pickle.load(open(sys.argv[1],'rb')); tid=int(sys.argv[2]); A,B=float(sys.argv[3])*1e6,float(sys.argv[4])*1e6; least=float(sys.argv[5]) if len(sys.argv)>5 else .4
F,st,N=D['F'],D['st'],D['names']; sw=C.defaultdict(list); rd=C.defaultdict(list); sm=C.defaultdict(list)
for t,new,old,cpu,why in D['cs']:
    if A-3e5<=t<=B+1e4: sw[new].append((t,1,None)); sw[old].append((t,0,why))
for r in D['rd']:
    if A-3e5<=r[0]<=B+1e4: rd[r[2]].append((r[0],r[1]))
for t,x in D['sm']:
    if A-3e5<=t<=B+1e4: sm[x].append(t)
def short(f):
    f=f.replace('larp-134-v6.exe!',''); q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return re.sub(r'^(hustler_pc|vodka|larp_\w+)::(render::)?','',f)[-58:]
def stack(t,x,n=6):
    s=st.get((t,x)) or []; fs=[short(F[i]) for i in s]
    own=[f for f in fs if not re.search(r'KernelBase|KERNELBASE|^std|sys::|Unknown|^core::|^alloc::',f)]
    k=[f for f in own if not f.startswith(('ntoskrnl','ntdll'))] ; lead=[f for f in own if f.startswith(('ntoskrnl','ntdll','l.exe'))][:2]
    return ' < '.join(lead+k[:n])
t=B; path=[]; tot=C.Counter(); x=tid; guard=0
while t>A and guard<4000:
    guard+=1
    e=sw[x]; i=bisect.bisect_left(e,(t,-1,''))-1
    while i>=0 and e[i][0]>=t: i-=1
    if i<0: path.append((t,t,x,'(start of trace)')); break
    at,isin,why=e[i]
    if isin:   # it ran at..t; sampled stacks in it
        s=[stack(q,x,4) for q in sm[x] if at<=q<=t]; w=C.Counter(s).most_common(2)
        path.append((max(at,A),t,x,'RUNS  '+' || '.join(f'{n}x {a[:170]}' for a,n in w)))
        tot[(N.get(x) or 'title','runs')]+=t-max(at,A); 
        # why was it not running before
        j=i-1
        while j>=0 and e[j][1]: j-=1
        if j<0: break
        off,_,why=e[j]
        r=[q for q in rd[x] if off<=q[0]<=at+5]
        if why=='Waiting' and r:
            rt,who=r[-1]
            path.append((rt,at,x,f'READY, not run yet; had slept {(at-off)/1e3:.1f} ms at {stack(at,x,5)[:230]}'))
            tot[('','ready but not on a core')]+=at-rt
            if who in(0,x) or who not in N: path.append((off,rt,x,f'WOKEN BY {who} (not the game, a timer, or the card)')); tot[('','outside: '+stack(at,x,3)[:90])]+=rt-max(off,A); t=off
            else: t=rt; x=who
        else: path.append((off,at,x,f'OFF ({why}) {stack(at,x,4)[:200]}')); tot[('','off: '+str(why))]+=at-max(off,A); t=off
    else: t=at-1 if at<t else t-1
for a,b,x,s in reversed(path):
    if (b-a)/1e3>=least: print(f'{a/1e6:.4f} +{(b-a)/1e3:5.1f} {(N.get(x) or "title")[:14]:14s} {x:6d} {s[:400]}')
print('--- ms:'); [print(f'  {v/1e3:6.1f} {k}') for k,v in tot.most_common(14)]
