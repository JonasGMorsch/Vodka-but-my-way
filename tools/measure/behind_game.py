"""Runs a command at idle priority; while the game is open, it and all it starts stay on the last two cores (threads 32 to 35; 12/27, user: "you can use the latest 2 cores from now on"), else on all (12/26, user's wish).
usage: behind_game.py <program> [arguments]     Touches nothing but the processes it started itself.
(12/27: it did not keep to that. A process whose parent had ended long ago counted as ours once Windows gave that parent's number to one of ours: Explorer was held to the last core, and
with it all that was opened from it, the game too: 7 fps. A child has to be younger than its parent now, and the script must still be able to undo what it did: all get their cores back at the end.)"""
import ctypes as c, ctypes.wintypes as w, subprocess, sys, time
k=c.WinDLL('kernel32',use_last_error=True)
class PE(c.Structure): _fields_=[('size',w.DWORD),('u',w.DWORD),('pid',w.DWORD),('heap',c.c_size_t),('mod',w.DWORD),('threads',w.DWORD),('ppid',w.DWORD),('pri',w.LONG),('flags',w.DWORD),('exe',c.c_wchar*260)]
k.CreateToolhelp32Snapshot.restype=w.HANDLE; k.OpenProcess.restype=w.HANDLE
for f in('Process32FirstW','Process32NextW'): getattr(k,f).argtypes=[w.HANDLE,c.POINTER(PE)]
k.SetProcessAffinityMask.argtypes=[w.HANDLE,c.c_size_t]; k.SetPriorityClass.argtypes=[w.HANDLE,w.DWORD]; k.CloseHandle.argtypes=[w.HANDLE]; k.GetCurrentProcess.restype=w.HANDLE
LAST,ALL=0xF00000000,(1<<36)-1
def table():
    s=k.CreateToolhelp32Snapshot(2,0); e=PE(); e.size=c.sizeof(PE); o=[]; ok=k.Process32FirstW(s,c.byref(e))
    while ok: o.append((e.pid,e.ppid,e.exe.lower())); ok=k.Process32NextW(s,c.byref(e))
    k.CloseHandle(s); return o
playing=lambda t:any(x[2]=='larp-134-v6.exe' for x in t)
k.GetProcessTimes.argtypes=[w.HANDLE]+[c.POINTER(c.c_uint64)]*4
def born(pid):   # 0: not to be asked
    h=k.OpenProcess(0x1000,False,pid)
    if not h: return 0
    a,b,d,e=(c.c_uint64() for _ in range(4)); ok=k.GetProcessTimes(h,c.byref(a),c.byref(b),c.byref(d),c.byref(e)); k.CloseHandle(h); return a.value if ok else 0
def family(root,t,at):   # {pid: when it began}: those that descend from root, each younger than its parent
    mine={root:at}; more=True
    while more:
        more=False
        for a,b,_ in t:
            if b in mine and a not in mine and a!=root:
                x=born(a)
                if x and x>=mine[b]: mine[a]=x; more=True
    return mine
def limit(pid,mask):
    h=k.OpenProcess(0x0200|0x1000,False,pid)
    if h: k.SetProcessAffinityMask(h,mask); k.SetPriorityClass(h,0x40); k.CloseHandle(h)
k.SetPriorityClass(k.GetCurrentProcess(),0x40); now=playing(table()); k.SetProcessAffinityMask(k.GetCurrentProcess(),LAST if now else ALL)
p=subprocess.Popen(sys.argv[1:]); print('on the last two cores' if now else 'on all threads, no game is open',flush=True); seen={}; start=born(p.pid)
while p.poll() is None:
    t=table(); g=playing(t); mask=LAST if g else ALL
    if g!=now: print(time.strftime('%H:%M:%S'),'the game is open: last two cores only' if g else 'the game is closed: all threads',flush=True); now=g; seen.clear()
    mine=family(p.pid,t,start)
    for x,at in mine.items():
        if seen.get((x,at))!=mask: limit(x,mask); seen[x,at]=mask
    time.sleep(1)
for x,at in seen:   # (whoever outlives this)
    if seen[x,at]!=ALL and born(x)==at: limit(x,ALL)
sys.exit(p.returncode)
