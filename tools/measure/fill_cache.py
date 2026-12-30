"""12/25: brings the PC to its usual state before a test: free memory filled with file cache by reading the game's files (reads only).
usage: py -3.11 -I fill_cache.py <folder> [free GB left=1.5]"""
import ctypes as c,os,sys
class P(c.Structure): _fields_=[('cb',c.c_uint32)]+[(x,c.c_size_t) for x in('ct','cl','cp','pt','pa','sc','kt','kp','kn','page')]+[(x,c.c_uint32) for x in 'hpt']
L=[c.c_size_t*22][0]()
def free():
    n=c.c_ulong(); r=c.WinDLL('ntdll').NtQuerySystemInformation(80,L,c.sizeof(L),c.byref(n)); assert r==0,hex(r&0xffffffff)
    return (L[0]+L[1])*4096/2**30   # zeroed + free lists
left=float(sys.argv[2]) if len(sys.argv)>2 else 1.5; print('free GB before',round(free(),1)); F=[]
for d,_,f in os.walk(sys.argv[1]): F+=[os.path.join(d,x) for x in f]
F.sort(key=lambda p:-os.path.getsize(p)); done=0; b=bytearray(8<<20)
for p in F:
    if free()<left: break
    try:
        with open(p,'rb',buffering=0) as f:
            while (n:=f.readinto(b)):
                done+=n
                if done%(1<<30)<n and free()<left: break
    except OSError: pass
print('read GB',round(done/2**30,1),'free GB after',round(free(),1))
