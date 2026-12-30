"""The chain of the title's jobs behind each wait of its main thread, from LARP_JOB_LOG (12/25). Back from the end of the wait: the job that ended it, when it
was put (time in the queue counts apart), the job that put it (or that it followed on the same worker), and so on to the beginning of the wait.
usage: job_path.py <jobs.bin> [rows=25] [wait return address hex]"""
import sys,struct,bisect,collections as Co
import numpy as np
f=open(sys.argv[1],'rb').read(); ROW=int(sys.argv[2]) if len(sys.argv)>2 else 25; ONLY=int(sys.argv[3],16) if len(sys.argv)>3 else None
hz,base,nt=struct.unpack_from('<QQQ',f); o=24; R=[];P=[];W=[]
for _ in range(nt):
    tid,n=struct.unpack_from('<QQ',f,o); o+=16; a=np.frombuffer(f,'<u8',n*6,o).reshape(n,6); o+=n*48
    k=a[:,5]&0xff
    for v,x in ((R,a[k==0]),(P,a[k==1]),(W,a[k==2])): v.append(np.column_stack([x,np.full(len(x),tid,'<u8')]))
R=np.concatenate(R);P=np.concatenate(P);W=np.concatenate(W); us=hz/1e6; t0=int(min(R[:,0].min(),P[:,0].min())); sec=(int(R[:,1].max())-t0)/hz
rva=lambda x:'%x'%(x-base) if base<=x<base+0xc000000 else ('0' if x==0 else hex(x))
KIND={0x2570310:'',0x256fa70:'task ',0x4eaa040:'node '}
def nm(r):
    c,i=int(r[3])-base,int(r[4])
    if i>>63: return 'loop '+rva(i&((1<<63)-1))
    return KIND.get(c,rva(int(r[3]))+' > ')+rva(i) if i else rva(int(r[3]))
print('%.2f s: %d jobs run (%d threads), %d put, %d waits'%(sec,len(R),len(set(R[:,6])),len(P),len(W)))
main=Co.Counter(W[:,6]).most_common(1)[0][0]; w=W[(W[:,6]==main)&(W[:,1]-W[:,0]>200*us)]
rets=Co.Counter(int(x) for x in w[:,3]); turns=max(1,max(rets.values()))
R=R[np.argsort(R[:,1],kind='stable')]; ends=R[:,1].astype(np.int64); byT={}
for t in set(R[:,6]):
    x=R[R[:,6]==t]; x=x[np.argsort(x[:,0],kind='stable')]; byT[int(t)]=(x[:,0].astype(np.int64).tolist(),x)
P=P[np.argsort(P[:,0],kind='stable')]; puts=Co.defaultdict(list)
for i,r in enumerate(P): puts[int(r[2])].append((int(r[0]),i))
def running(t,at):
    "the innermost job thread t ran at `at`"
    x=byT.get(t); 
    if not x: return None
    i=bisect.bisect_right(x[0],at)-1
    for j in range(i,max(-1,i-6),-1):
        if int(x[1][j][1])>=at: return x[1][j]
    return None
tot=Co.defaultdict(lambda:[0,Co.Counter(),Co.Counter(),0,0,0,Co.Counter()])
for r in w:
    s,e,k=int(r[0]),int(r[1]),int(r[3])
    if ONLY is not None and k-base!=ONLY: continue
    T=tot[k]; T[0]+=1; T[3]+=e-s
    # who ended it: the job whose end lies nearest before (or just after) it
    i=bisect.bisect_right(ends,e+int(40*us)); c=[j for j in range(max(0,i-40),i) if ends[j]>e-int(120*us) and int(R[j][0])<e]
    if not c: T[1]['(ended by no job)']+=e-s; continue
    j=min(c,key=lambda j:abs(int(ends[j])-e)); cur=R[j]; t=e; g=0; T[6][nm(cur)]+=1
    while t>s and g<300:
        g+=1; a=max(s,int(cur[0])); T[1][nm(cur)]+=max(0,t-a); T[4]+=1; t=a
        if t<=s: break
        q=puts.get(int(cur[2]),[]); z=bisect.bisect_right(q,(int(cur[0]),1<<60))-1; prev=None
        if z>=0 and int(cur[0])-q[z][0]<20000*us:
            p=P[q[z][1]]; pt=int(p[0]); d=t-max(s,pt); T[2]['%s (priority %d)'%(nm(cur),int(cur[5])>>16&255)]+=d; T[5]+=d; t=max(s,pt)
            if t<=s: break
            prev=running(int(p[6]),pt)
            if prev is None:
                # put by the worker right behind a job: that one opened it
                x=byT.get(int(p[6])); z=bisect.bisect_right(x[0],pt)-1 if x else -1
                if z<0 or pt-int(x[1][z][1])>30*us: T[1]['(put by the main thread)' if int(p[6])==main else '(put by thread outside a job)']+=t-s; break
                prev=x[1][z]; t=max(s,int(prev[1]))
        else:
            # followed on the same worker
            x=byT[int(cur[6])]; z=bisect.bisect_left(x[0],int(cur[0]))-1
            if z<0: break
            prev=x[1][z]; t=min(t,max(s,int(prev[1])))
        cur=prev
for k,T in sorted(tot.items(),key=lambda q:-q[1][3]):
    n=T[0]; ms=lambda v:v/hz*1e3/n
    print('\nwait at %s: %d (%.1f a turn), %.2f ms each; in jobs %.2f, those on the chain waiting in the queue %.2f; %.1f jobs'%(rva(k),n,n/turns,ms(T[3]),ms(sum(T[1].values())),ms(T[5]),T[4]/n))
    for a,c in T[1].most_common(ROW): print('   run   %6.3f ms  %s'%(ms(c),a))
    for a,c in T[2].most_common(max(5,ROW//3)): print('   queue %6.3f ms  %s'%(ms(c),a))
    print('   last: '+', '.join('%s %d%%'%(a,100*c/n) for a,c in T[6].most_common(6)))
# which jobs are long at all
L=Co.defaultdict(lambda:[0,0,0])
for r in R:
    x=L[nm(r)]; d=int(r[1])-int(r[0]); x[0]+=d; x[1]+=1; x[2]=max(x[2],d)
print('\nall jobs by time: ms a turn, times a turn, mean us, longest us')
for a,x in sorted(L.items(),key=lambda q:-q[1][0])[:ROW]: print('  %6.2f %7.1f %7.0f %7.0f  %s'%(x[0]/hz*1e3/turns,x[1]/turns,x[0]/x[1]/us,x[2]/us,a))
