"""12/29: runs a command at idle priority on all cores, and on the last two alone as long as a game is open (looked at every 2 s, with all it started).
usage: polite.py <program> [arguments]"""
import ctypes as C,subprocess,sys,time
from ctypes import wintypes as W
k=C.WinDLL('kernel32'); k.OpenProcess.restype=C.c_void_p; k.CreateToolhelp32Snapshot.restype=C.c_void_p
for f,a in ((k.SetProcessAffinityMask,[C.c_void_p,C.c_size_t]),(k.SetPriorityClass,[C.c_void_p,C.c_uint32]),(k.CloseHandle,[C.c_void_p]),(k.Process32FirstW,[C.c_void_p,C.c_void_p]),(k.Process32NextW,[C.c_void_p,C.c_void_p])): f.argtypes=a
class P(C.Structure): _fields_=[('n',W.DWORD),('u',W.DWORD),('pid',W.DWORD),('h',C.c_size_t),('m',W.DWORD),('t',W.DWORD),('pp',W.DWORD),('b',C.c_long),('f',W.DWORD),('name',C.c_wchar*260)]
def all_():
    s=k.CreateToolhelp32Snapshot(2,0); e=P(); e.n=C.sizeof(P); o=[]; r=k.Process32FirstW(s,C.byref(e))
    while r: o.append((e.pid,e.pp,e.name.lower())); r=k.Process32NextW(s,C.byref(e))
    k.CloseHandle(s); return o
GAMES={'larp-134-v6.exe','victory-amd.exe','vodka.exe'}; import os
def limit(pid,mask):
    h=k.OpenProcess(0x0600,False,pid)
    if h: k.SetProcessAffinityMask(h,mask); k.SetPriorityClass(h,0x40); k.CloseHandle(h)
open_=lambda: any(n in GAMES for _,_,n in all_()); last=0xF00000000 if open_() else 0xFFFFFFFFF; limit(os.getpid(),last)
p=subprocess.Popen(sys.argv[1:])
while p.poll() is None:
    time.sleep(2); L=all_(); m=0xF00000000 if any(n in GAMES for _,_,n in L) else 0xFFFFFFFFF
    if m!=last:
        last=m; T={os.getpid()}
        for _ in range(6): T|={a for a,b,_n in L if b in T}
        [limit(x,m) for x in T]; print('a game is open: last two cores' if m==0xF00000000 else 'no game: all cores',flush=True)
sys.exit(p.returncode)
