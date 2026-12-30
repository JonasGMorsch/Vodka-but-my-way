"""What opens each half of the frame (12/24). Finds where a group of threads starts working after an idle stretch and walks back through who woke whom.
usage: py -3.11 -I gate.py <pack> <image.dll> <base hex> <group: rec|sim> [how many=3] [ms back=16]"""
import sys,pickle,bisect,collections,re,struct,runpy
a=sys.argv; D=pickle.load(open(a[1],'rb')); d=open(a[2],'rb').read(); base=int(a[3],16); grp=a[4]; K=int(a[5]) if len(a)>5 else 3; BACK=float(a[6])*1000 if len(a)>6 else 16000
F=D['F'];N=D['names'];st=D['st']
pe=struct.unpack_from('<I',d,60)[0]; ns=struct.unpack_from('<H',d,pe+6)[0]; so=struct.unpack_from('<H',d,pe+20)[0]; pr,ps=struct.unpack_from('<II',d,pe+24+112+24); sec=[struct.unpack_from('<8sIIII',d,pe+24+so+40*i) for i in range(ns)]
off=lambda r: next((r-q[2]+q[4] for q in sec if q[2]<=r<q[2]+max(q[1],q[3])),None)
o=off(pr); R=sorted(x for x in (struct.unpack_from('<III',d,o+12*i) for i in range(ps//12)) if x[0]); S0=[x[0] for x in R]
def root(p):
    i=bisect.bisect_right(S0,p)-1; g=R[i] if i>=0 and p<R[i][1] else None; r=p&~0xff
    if g:
        for _ in range(8):
            u=off(g[2])
            if u is None or not d[u]>>3&4: break
            g=struct.unpack_from('<III',d,u+4+2*((d[u+2]+1)&~1))
        r=g[0]
    return r
def nm(f):
    m=re.match(r'"Unknown"!0x([0-9a-f]+)$',f)
    if m: p=int(m[1],16)-base; return 'T:%x'%root(p) if 0<=p<0xb06d000 else '?'
    f=re.sub(r'<[^<>]*>','',f.replace('larp-134-v6.exe!','')); return f[-40:]
W={27876,55840,7492,50792,47396,43680,55644,3348}; P5={42120,45532,33900,16500,55524}; REC={54092,21680,41016,36796,43068,46684,30532,46912}
G=REC if grp=='rec' else P5
who=lambda t:'worker%d'%(sorted(W).index(t)+1) if t in W else 'pool5' if t in P5 else 'recorder' if t in REC else N[t] if N.get(t,'Unknown') not in ('Unknown','') else 'game %d'%t
run=collections.defaultdict(list); on={}
for t,new,old,cpu,why in D['cs']:
    if old in on: run[old].append((on.pop(old),t))
    if new in N: on[new]=t
RS={t:[x for x,_ in v] for t,v in run.items()}
rd=collections.defaultdict(list)
for t,w,x,ours in D['rd']: rd[x].append((t,w if ours and w in N else 0))
sm=collections.defaultdict(list)
for t,x in D['sm']: sm[x].append(t)
T0=D['cs'][0][0]
# busy time of the group per half ms -> starts: 3 ms nearly idle, then busy
B=500; H=collections.Counter()
for t in G:
    for x,y in run[t]:
        while x<y: q=min(y,(x//B+1)*B); H[x//B]+=q-x; x=q
b0=T0//B; b1=D['cs'][-1][0]//B; S=[]
for i in range(b0+8,b1-6):
    if sum(H[j] for j in range(i-6,i))<1.0*B and sum(H[j] for j in range(i,i+4))>5*B: 
        if not S or i-S[-1]>16: S.append(i)
print(len(S),'starts; spacing ms p50',sorted(b-a_ for a_,b in zip(S,S[1:]))[len(S)//2]*B/1000)
def walk(t,tid,stop):
    out=[]
    while t>stop:
        v=run.get(tid); i=bisect.bisect_right(RS.get(tid,[]),t-1)-1
        if i<0: break
        x,y=v[i]
        if y<t: out.append((y,t,tid,'(off)')); t=y; continue
        s=[k for k in sm[tid][bisect.bisect_left(sm[tid],x):bisect.bisect_right(sm[tid],t)]]; c=collections.Counter()
        for k in s[-3:] or [x]:
            u=[nm(F[z]) for z in st.get((k,tid),()) if not F[z].startswith(('ntoskrnl','ntdll','KernelBase','win32u'))]
            c[' < '.join(u[:5])]+=1
        out.append((x,t,tid,c.most_common(1)[0][0] if c else '?')); t=x
        r=rd[tid]; q=bisect.bisect_right(r,(x,1<<40))-1; prev=v[i-1][1] if i else stop
        if q>=0 and r[q][0]>=prev:
            t=r[q][0]
            if r[q][1] and r[q][1]!=tid: tid=r[q][1]; continue
            out.append((prev,t,tid,'WAITS for Windows/GPU/timer')); t=prev
        else: t=prev
    return out
agg=collections.Counter()
for n,i in enumerate(S):
    f=min((x,t) for t in G for x,_ in run[t] if x>=i*B)
    w=walk(f[0]+1,f[1],f[0]-BACK)
    for x,y,t,c in w: agg[(re.sub(r'\d+$','',who(t)) if t not in P5 else 'pool5')+' | '+c.split(' < ')[-1 if 0 else 0][:40]]+=y-x
    if n in range(len(S)//2,len(S)//2+K):
        print('\n-- start at %.2f ms by %s; back in time:'%((f[0]-T0)/1000,who(f[1])))
        for x,y,t,c in w[:60]:
            if y-x>=60: print('  %7.2f ms before  %6.2f ms  %-20s %s'%((f[0]-x)/1000,(y-x)/1000,who(t),c[:150]))
