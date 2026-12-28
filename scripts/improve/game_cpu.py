"""The game's OWN processor time and memory, whatever else the PC does. Started by loop.py beside each start; costs well under 0.1% of one core.
usage: python game_cpu.py <out.csv> <program.exe> [longest wait and run in minutes]
Every 3 s a row: qpc, game_cycles, game_cpu_100ns, pc_busy_100ns, pc_total_100ns, perf_pct (the real clock as a share of the nominal one), game_ram_gb (what is in memory now).
At the end a line for each thread: '#thread,<name>,<id>,<sample>:<cycles>;...', to find the busiest one.
SPDX-License-Identifier: GPL-3.0-or-later"""
import ctypes as C,ctypes.wintypes as W,sys,time
out=sys.argv[1]; exe=sys.argv[2].lower(); lim=time.time()+60*float(sys.argv[3] if len(sys.argv)>3 else 10)
k=C.WinDLL('kernel32',use_last_error=True)
for f,r,a in (('OpenProcess',W.HANDLE,(W.DWORD,W.BOOL,W.DWORD)),('OpenThread',W.HANDLE,(W.DWORD,W.BOOL,W.DWORD)),('CreateToolhelp32Snapshot',W.HANDLE,(W.DWORD,W.DWORD)),
              ('GetThreadDescription',C.c_long,(W.HANDLE,C.POINTER(C.c_wchar_p))),('CloseHandle',W.BOOL,(W.HANDLE,)),('GetCurrentProcess',W.HANDLE,()),('SetPriorityClass',W.BOOL,(W.HANDLE,W.DWORD)),
              ('QueryProcessCycleTime',W.BOOL,(W.HANDLE,C.POINTER(C.c_uint64))),('QueryThreadCycleTime',W.BOOL,(W.HANDLE,C.POINTER(C.c_uint64))),
              ('GetProcessTimes',W.BOOL,(W.HANDLE,)+(C.POINTER(C.c_uint64),)*4),('GetSystemTimes',W.BOOL,(C.POINTER(C.c_uint64),)*3),('WaitForSingleObject',W.DWORD,(W.HANDLE,W.DWORD)),
              ('QueryPerformanceCounter',W.BOOL,(C.POINTER(C.c_uint64),)),('K32GetProcessMemoryInfo',W.BOOL,(W.HANDLE,C.c_void_p,W.DWORD))):
    g=getattr(k,f); g.restype=r; g.argtypes=a
class PE(C.Structure): _fields_=[('n',W.DWORD),('u',W.DWORD),('pid',W.DWORD),('h',C.c_size_t),('m',W.DWORD),('t',W.DWORD),('pp',W.DWORD),('b',C.c_long),('f',W.DWORD),('name',C.c_char*260)]
class TE(C.Structure): _fields_=[('n',W.DWORD),('u',W.DWORD),('tid',W.DWORD),('pid',W.DWORD),('b',C.c_long),('d',C.c_long),('f',W.DWORD)]
k.SetPriorityClass(k.GetCurrentProcess(),0x40)
def snap(flag,T,first,nxt):
    h=k.CreateToolhelp32Snapshot(flag,0); e=T(); e.n=C.sizeof(T); ok=getattr(k,first)(W.HANDLE(h),C.byref(e))
    while ok: yield e; ok=getattr(k,nxt)(W.HANDLE(h),C.byref(e))
    k.CloseHandle(h)
u=lambda f,*a:(lambda v:(f(*a,C.byref(v)),v.value)[1])(C.c_uint64())
pid=None
while not pid and time.time()<lim:
    pid=next((e.pid for e in snap(2,PE,'Process32First','Process32Next') if e.name.decode('mbcs').lower()==exe),None)
    if not pid: time.sleep(2)
if not pid: sys.exit('game never started')
P=k.OpenProcess(0x1000|0x100000,False,pid)
if not P: sys.exit('cannot open the game')
pdh=C.WinDLL('pdh'); q=C.c_void_p(); ct=C.c_void_p(); pdh.PdhOpenQueryW(None,0,C.byref(q)); pdh.PdhAddEnglishCounterW(q,r'\Processor Information(_Total)\% Processor Performance',0,C.byref(ct)); pdh.PdhCollectQueryData(q)
class PV(C.Structure): _fields_=[('st',W.DWORD),('v',C.c_double)]
def perf():
    v=PV(); pdh.PdhCollectQueryData(q); return v.v if pdh.PdhGetFormattedCounterValue(ct,0x200|0x8000,None,C.byref(v))==0 else float('nan')
class PM(C.Structure): _fields_=[('cb',W.DWORD),('faults',W.DWORD)]+[(x,C.c_size_t) for x in ('peak','now','a','b','c','d','page','peakpage')]
def ram():
    m=PM(); m.cb=C.sizeof(PM); return '%.2f'%(m.now/2**30) if k.K32GetProcessMemoryInfo(P,C.byref(m),m.cb) else ''
rows=[]; th={}; n=0
while time.time()<lim and k.WaitForSingleObject(P,3000)==0x102:
    if n%5==0:
        for e in snap(4,TE,'Thread32First','Thread32Next'):
            if e.pid==pid and e.tid not in th:
                h=k.OpenThread(0x800,False,e.tid)
                if h: th[e.tid]=[h,{}]
    a,b,c,d=(C.c_uint64() for _ in range(4)); k.GetProcessTimes(P,a,b,c,d); i,s,w=(C.c_uint64() for _ in range(3)); k.GetSystemTimes(i,s,w)
    rows.append((u(k.QueryPerformanceCounter),u(k.QueryProcessCycleTime,P),c.value+d.value,s.value+w.value-i.value,s.value+w.value,'%.1f'%perf(),ram()))
    for t in th.values(): t[1][n]=u(k.QueryThreadCycleTime,t[0])
    n+=1
with open(out,'w',encoding='utf-8') as f:
    f.write('qpc,game_cycles,game_cpu_100ns,pc_busy_100ns,pc_total_100ns,perf_pct,game_ram_gb\n'); f.writelines(','.join(map(str,r))+'\n' for r in rows)
    for tid,(h,v) in th.items():
        p=C.c_wchar_p(); k.GetThreadDescription(h,C.byref(p)); f.write('#thread,%s,%d,%s\n'%((p.value or '').replace(',',' '),tid,';'.join('%d:%d'%x for x in v.items())))
