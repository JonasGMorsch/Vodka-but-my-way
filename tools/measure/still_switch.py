"""12/29: reads (never writes) the running game's switch that keeps the last picture of the world. usage: still_switch.py <pid> <title base, hex> [seconds]"""
import ctypes as c,sys,time
from ctypes import wintypes as w
k=c.WinDLL('kernel32',use_last_error=True); k.OpenProcess.restype=w.HANDLE; k.ReadProcessMemory.argtypes=[w.HANDLE,c.c_void_p,c.c_void_p,c.c_size_t,c.c_void_p]
h=k.OpenProcess(0x1010,False,int(sys.argv[1])); base=int(sys.argv[2],16); last=None; end=time.time()+float(sys.argv[3] if len(sys.argv)>3 else 0)
def rd(a,n):
    b=c.create_string_buffer(n); return b.raw if k.ReadProcessMemory(h,a,b,n,None) else None
while True:
    p=rd(base+0x74F8AB8,8); s=int.from_bytes(p or b'','little'); d=rd(s,0x20) if s else None
    now=None if not d else (d[8],int.from_bytes(d[12:16],'little'),d[0x18])
    if now!=last: print(time.strftime('%H:%M:%S'),'no answer' if now is None else 'ready %d, bits %#x (2 = my pause fix, 4 = pause menu), other %d'%now,flush=True); last=now
    if time.time()>=end: break
    time.sleep(.2)
