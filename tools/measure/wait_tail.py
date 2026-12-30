"""The main thread's waits frame by frame, not their mean (12/26): turn length, wait, and the worst turns. usage: wait_tail.py <jobs.bin> [...]"""
import sys,struct,collections as Co
import numpy as np
for fn in sys.argv[1:]:
    f=open(fn,'rb').read(); hz,base,nt=struct.unpack_from('<QQQ',f); o=24; W=[]; R=[]
    for _ in range(nt):
        t,n=struct.unpack_from('<QQ',f,o); o+=16; a=np.frombuffer(f,'<u8',n*6,o).reshape(n,6); o+=n*48
        w=a[(a[:,5]&255)==2]; W.append((len(w),w)); R.append(a[(a[:,5]&255)==0][:,:2])
    w=max(W,key=lambda x:x[0])[1]; w=w[np.argsort(w[:,0])]; mark=w[(w[:,3]-base)==0x6c539a]; T=mark[:,0].astype(np.int64)
    tl=np.diff(T)/hz*1e3; wt=np.array([((w[(w[:,0]>=a)&(w[:,0]<b)][:,1]-w[(w[:,0]>=a)&(w[:,0]<b)][:,0]).astype(np.int64).sum())/hz*1e3 for a,b in zip(T[:-1],T[1:])])
    q=lambda x:' '.join('%5.1f'%np.percentile(x,p) for p in(50,90,95,99,100))
    print('%-14s %d turns | turn ms p50 p90 p95 p99 max: %s | wait: %s | rest: %s'%(fn.split('jobs-')[-1],len(tl),q(tl),q(wt),q(tl-wt)))
