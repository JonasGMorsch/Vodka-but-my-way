"""The title's main thread through a frame (12/25): each place it waits at and each run between, ms a frame, and how many of the title's workers and of all
threads of the game run meanwhile. Narrow and long = what holds the frame. usage: main_phases.py <title image> <pack> [rows=30]"""
import sys
ROW=int(sys.argv[3]) if len(sys.argv)>3 else 30
sys.argv=sys.argv[:3]
src=open(__file__.replace('main_phases.py','starved.py'),encoding='utf-8').read(); a=src.index("low=[]"); b=src.index("tot=sum(hist"); K=3; ROWS=5
exec(src[:src.index("ev.sort(); w=0;")].replace("K=int(sys.argv[3]) if len(sys.argv)>3 else 3; ROWS=int(sys.argv[4]) if len(sys.argv)>4 else 16","").replace("replace('starved.py'","replace('main_phases.py'"))
import itertools
def curve(evs):
    evs.sort(); T_=[];C_=[];w=0;acc=0;last=None
    for t,d in evs:
        if last is not None: acc+=w*(t-last)
        last=t; w+=d; T_.append(t); C_.append((acc,w))
    def f(t):
        i=bisect.bisect_right(T_,t)-1
        return 0 if i<0 else C_[i][0]+C_[i][1]*(t-T_[i])
    return f
wide=curve(ev); lists=curve([x for tid in iv if str(N.get(tid)).startswith('larp-list') for s,e in iv[tid] for x in((s,1),(e,-1))])
sub=set()
for (t,tid),v in st.items():
    if any(nm[f]=='T:43c4140' for f in v[-8:]): sub.add(tid)
subs=curve([x for tid in sub for s,e in iv[tid] for x in((s,1),(e,-1))]); every=curve([x for tid in iv if tid for s,e in iv[tid] for x in((s,1),(e,-1))])
main=next(t for t in N if N[t]=='title-main')
A=Co.defaultdict(lambda:[0,0,0,0,0,0]); out=None; seq=[]
def add(k,s,e):
    x=A[k]; x[0]+=e-s; x[1]+=1; x[2]+=wide(e)-wide(s); x[3]+=lists(e)-lists(s); x[4]+=subs(e)-subs(s); x[5]+=every(e)-every(s); seq.append((s,e,k))
start=None
for c in D['cs']:
    t,new,old=c[0],c[1],c[2]
    if new==main:
        if out is not None:
            v=st.get((t,main)); add(' < '.join([nm[x] for x in v if nm[x].startswith('T:')][:5]) if v else '?',out,t)
        start=t; out=None
    if old==main:
        if start is not None: add('(running)',start,t)
        out=t; start=None
span=seq[-1][1]-seq[0][0]
# a frame of the main thread: from one coming to 23cb230's caller... counted by its world join
fr=sum(1 for s,e,k in seq if k.startswith('T:5098940 < T:67b770') and e-s>0) ; J=[s for s,e,k in seq if 'T:67b770' in k]; fr=1+sum(1 for x,y in zip(J,J[1:]) if y-x>12000)
print('main loop: %d turns, %.1f ms each'%(fr,span/1e3/fr)); print('  ms/turn  times  workers  lists  subrender  all   place')
for k,x in sorted(A.items(),key=lambda q:-q[1][0])[:ROW]: print('  %6.2f  %5.1f  %6.1f  %5.1f  %6.1f  %6.1f   %s'%(x[0]/1e3/fr,x[1]/fr,x[2]/x[0],x[3]/x[0],x[4]/x[0],x[5]/x[0],k))
# order inside a turn: median start of each large place
B_=Co.defaultdict(list); 
for s,e,k in seq:
    if e-s<100: continue
    i=bisect.bisect_right(J,s)-1
    if i<0: continue
    B_[k].append((s,e))
