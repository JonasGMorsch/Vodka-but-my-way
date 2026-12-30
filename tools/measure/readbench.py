"""CPU a MB of reading the SSD store's records: through Windows' file cache (cold, warm) and around it (12/26). Reads only.
usage: readbench.py [records]"""
import ctypes as c,struct,random,time,glob,os,sys
from ctypes import wintypes as w
K=c.WinDLL('kernel32',use_last_error=True); K.CreateFileW.restype=c.c_void_p; K.CreateFileW.argtypes=[w.LPCWSTR,w.DWORD,w.DWORD,c.c_void_p,w.DWORD,w.DWORD,c.c_void_p]
class OV(c.Structure): _fields_=[('i',c.c_void_p),('ih',c.c_void_p),('o',w.DWORD),('oh',w.DWORD),('e',c.c_void_p)]
K.ReadFile.argtypes=[c.c_void_p,c.c_void_p,w.DWORD,c.POINTER(w.DWORD),c.POINTER(OV)]; K.VirtualAlloc.restype=c.c_void_p; K.VirtualAlloc.argtypes=[c.c_void_p,c.c_size_t,w.DWORD,w.DWORD]
D='@WORK@/GTA6/PrivateBuildV6/cache/dstorage'; n=int(sys.argv[1]) if len(sys.argv)>1 else 3000
R=[]
for ix in sorted(glob.glob(D+'/zlib-*.idx')):
    b=open(ix,'rb').read()[48:]; dat=ix[:-3]+'dat'
    for i in range(0,len(b)-71,72):
        o,p,l,_,_=struct.unpack_from('<QIIII',b,i+48); R.append((dat,o+56+p,l))
s=sorted(l for _,_,l in R); print(len(R),'records, bytes: median',s[len(s)//2],'90%',s[len(s)*9//10],'most',s[-1],'mean',sum(s)//len(s))
random.seed(5); random.shuffle(R); A,B=R[:n],R[n:2*n]; dst=K.VirtualAlloc(None,1<<28,0x3000,4); buf=K.VirtualAlloc(None,1<<28,0x3000,4); c.memset(dst,1,1<<27); c.memset(buf,1,1<<27); S=c.c_ulong(0)
K.GetCurrentProcess.restype=c.c_void_p; K.QueryProcessCycleTime.argtypes=[c.c_void_p,c.POINTER(c.c_ulonglong)]
def cpu(): x=c.c_ulonglong(); K.QueryProcessCycleTime(K.GetCurrentProcess(),c.byref(x)); return x.value
def call(n=20000):
    v=OV(); a=cpu()
    for _ in range(n): OV(o=1,oh=2); c.byref(S)
    return (cpu()-a)/n
def run(name,L,flags,copy=True):
    H={}; 
    for f,_,_ in L:
        if f not in H: H[f]=K.CreateFileW(f,0x80000000,7,None,3,flags,None)
    t=time.perf_counter(); u=cpu(); mb=0
    for f,o,l in L:
        a,e=(o&~4095,(o+l+4095)&~4095) if flags&0x20000000 else (o,o+l)
        v=OV(o=a&0xffffffff,oh=a>>32); 
        if not K.ReadFile(H[f],buf if flags&0x20000000 else dst,e-a,c.byref(S),c.byref(v)) or S.value<o+l-a: print('failed',c.get_last_error()); return
        if copy and flags&0x20000000: c.memmove(dst,buf+(o-a),l)
        mb+=l
    v=cpu(); mb/=1e6; T=time.perf_counter()-t
    print('%-40s %5.0f MB %6.0f MB/s one thread, %5.0f thousand cycles a MB, %5.0f a read; %5.0f us a read'%(name,mb,mb/T,(v-u)/mb/1e3,(v-u)/len(L)/1e3,T/len(L)*1e6))
    for h in H.values(): K.CloseHandle(c.c_void_p(h))
R3=R[2*n:3*n]
run('around the cache, straight to its place',R3,0x20000000,False); run('around the cache + own copy',B,0x20000000); run('through the cache, first read',A,0); run('through the cache, again',A,0); run('through the cache, a third time',A,0)
run('around the cache, straight, again',R3,0x20000000,False)
