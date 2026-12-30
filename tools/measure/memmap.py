"""12/28: what a running game's memory is made of, reading only. usage: memmap.py [seconds between looks: 0 = one look]
Committed bytes by kind; how much of it is in RAM is asked for one page in 64 (large pages are always there). Rests between steps, for somebody plays."""
import ctypes as C,collections,re,subprocess,sys,time
from ctypes import wintypes as W
k=C.WinDLL('kernel32',use_last_error=True); k.GetCurrentProcess.restype=C.c_void_p; k.SetProcessAffinityMask.argtypes=[C.c_void_p,C.c_size_t]; k.SetPriorityClass.argtypes=[C.c_void_p,C.c_uint32]
k.SetProcessAffinityMask(k.GetCurrentProcess(),0xF00000000); k.SetPriorityClass(k.GetCurrentProcess(),0x40)
k.OpenProcess.restype=C.c_void_p; pid=int(re.search(r'"larp-134-v6.exe","(\d+)"',subprocess.run(['tasklist','/fo','csv'],capture_output=True,text=True).stdout)[1]); P=k.OpenProcess(0x1410,False,pid)
class MBI(C.Structure): _fields_=[('b',C.c_void_p),('ab',C.c_void_p),('ap',W.DWORD),('pi',W.WORD),('rs',C.c_size_t),('st',W.DWORD),('pr',W.DWORD),('ty',W.DWORD)]
class WX(C.Structure): _fields_=[('va',C.c_void_p),('f',C.c_uint64)]
k.VirtualQueryEx.argtypes=[C.c_void_p,C.c_void_p,C.POINTER(MBI),C.c_size_t]; Q=k.K32QueryWorkingSetEx; Q.argtypes=[C.c_void_p,C.c_void_p,W.DWORD]; N=k.K32GetMappedFileNameW; N.argtypes=[C.c_void_p,C.c_void_p,C.c_wchar_p,W.DWORD]
A={}; a=0; m=MBI(); n=0; t=time.time()
while k.VirtualQueryEx(P,a,C.byref(m),C.sizeof(m)):
    a=(m.b or 0)+m.rs; n+=1
    if n%2000==0: time.sleep(.004)
    if m.st==0x1000 and not m.pr&0x100: A.setdefault(m.ab,[0,m.ty,m.ap,[]]); A[m.ab][0]+=m.rs; A[m.ab][3].append((m.b,m.rs))
print('%d regions, %d allocations, looked in %.1f s'%(n,len(A),time.time()-t)); K=collections.defaultdict(lambda:[0,0,0]); big=[]
for ab,(size,ty,ap,parts) in A.items():
    ps=[b+o for b,s in parts for o in range(0,s,4096*64)][:20000]; x=(WX*len(ps))(*[WX(p,0) for p in ps]); Q(P,x,C.sizeof(x)); there=sum(w.f&1 for w in x)/max(1,len(ps)); lg=any(w.f>>22&1 and w.f&1 for w in x)
    if len(ps)>400: time.sleep(.002)
    kind={0x20000:'private',0x40000:'mapped',0x1000000:'image'}.get(ty,hex(ty)); nm=''
    if ty==0x40000:
        s=C.create_unicode_buffer(400); nm='file' if N(P,ab,s,400) else 'section'
        if nm=='file': nm='file '+re.sub(r'.*\\','',s.value)[-28:] if size>64<<20 else 'files'
    pr={0x04:'rw',0x404:'rw write combined',0x02:'r',0x40:'rwx',0x204:'rw uncached'}.get(ap,hex(ap)); c='>=256M' if size>=256<<20 else '32..256M' if size>=32<<20 else '2..32M' if size>=2<<20 else '<2M'
    q=K[(kind,nm,pr,c,'2 MiB pages' if lg else '')]; q[0]+=size; q[1]+=size*there; q[2]+=1
    if size>=96<<20: big.append((size,ab,kind,nm,pr,there,lg))
M=1<<20; print('committed %.0f MiB, in RAM about %.0f MiB'%(sum(v[0] for v in K.values())/M,sum(v[1] for v in K.values())/M))
for q,v in sorted(K.items(),key=lambda z:-z[1][0])[:26]: print('%7.0f MiB, %7.0f in RAM, %6d x %s'%(v[0]/M,v[1]/M,v[2],' '.join(x for x in q if x)))
print('--- the largest'); 
for s,ab,kd,nm,pr,th,lg in sorted(big,reverse=True)[:34]: print('%7.0f MiB at %#014x %3.0f%% in RAM %s %s %s%s'%(s/M,ab,th*100,kd,nm,pr,' large' if lg else ''))
