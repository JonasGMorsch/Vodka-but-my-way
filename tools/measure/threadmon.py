"""Per-thread CPU (with thread names) + GPU engine sampler for a running victory.exe.
Usage: py threadmon.py runNN [--every 1.0] [--proc victory]
Writes logs/runNN.threads.csv  (t,tid,name,cpu_pct_of_core)  every --every seconds (threads >=2% only)
       logs/runNN.gpu.csv      (t,engtype,pct)  ~every 2s, summed per engine type for the process
Read-only: opens threads with QUERY_LIMITED_INFORMATION; never touches the process otherwise."""
import ctypes, ctypes.wintypes as W, sys, time, subprocess, threading, os, re
k = ctypes.WinDLL('kernel32', use_last_error=True)
TH32CS_SNAPTHREAD, TH32CS_SNAPPROCESS = 4, 2
class THREADENTRY32(ctypes.Structure):
    _fields_ = [('dwSize', W.DWORD), ('cntUsage', W.DWORD), ('th32ThreadID', W.DWORD), ('th32OwnerProcessID', W.DWORD),
                ('tpBasePri', W.LONG), ('tpDeltaPri', W.LONG), ('dwFlags', W.DWORD)]
class PROCESSENTRY32W(ctypes.Structure):
    _fields_ = [('dwSize', W.DWORD), ('cntUsage', W.DWORD), ('th32ProcessID', W.DWORD), ('th32DefaultHeapID', ctypes.c_void_p),
                ('th32ModuleID', W.DWORD), ('cntThreads', W.DWORD), ('th32ParentProcessID', W.DWORD), ('pcPriClassBase', W.LONG),
                ('dwFlags', W.DWORD), ('szExeFile', W.WCHAR * 260)]
k.CreateToolhelp32Snapshot.restype = W.HANDLE
k.OpenThread.restype = W.HANDLE
GetThreadDescription = getattr(k, 'GetThreadDescription', None)
def find_pid(name):
    s = k.CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0); e = PROCESSENTRY32W(); e.dwSize = ctypes.sizeof(e)
    ok = k.Process32FirstW(s, ctypes.byref(e)); pid = None
    while ok:
        if e.szExeFile.lower() == name.lower() + '.exe': pid = e.th32ProcessID
        ok = k.Process32NextW(s, ctypes.byref(e))
    k.CloseHandle(s); return pid
def tids(pid):
    s = k.CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0); e = THREADENTRY32(); e.dwSize = ctypes.sizeof(e); out = []
    ok = k.Thread32First(s, ctypes.byref(e))
    while ok:
        if e.th32OwnerProcessID == pid: out.append(e.th32ThreadID)
        ok = k.Thread32Next(s, ctypes.byref(e))
    k.CloseHandle(s); return out
handles, names = {}, {}
def times(tid):
    h = handles.get(tid)
    if h is None:
        h = k.OpenThread(0x0800, False, tid)  # THREAD_QUERY_LIMITED_INFORMATION
        if not h: return None
        handles[tid] = h
        nm = ''
        if GetThreadDescription:
            p = ctypes.c_wchar_p()
            if GetThreadDescription(W.HANDLE(h), ctypes.byref(p)) >= 0 and p.value: nm = p.value
        names[tid] = re.sub(r'[,\s]+', '_', nm) or '-'
    c, x, kt, ut = W.FILETIME(), W.FILETIME(), W.FILETIME(), W.FILETIME()
    if not k.GetThreadTimes(W.HANDLE(h), ctypes.byref(c), ctypes.byref(x), ctypes.byref(kt), ctypes.byref(ut)): return None
    f = lambda t: (t.dwHighDateTime << 32 | t.dwLowDateTime) / 1e4
    return f(kt) + f(ut)
def gpu_loop(pid, path, stop):
    # Ends by itself when the game exits (a while($true) loop leaked one PowerShell per run, 12/03).
    ps = (r"while(Get-Process -Id %d -ErrorAction SilentlyContinue){$s=Get-Counter '\GPU Engine(pid_%d_*)\Utilization Percentage' -ErrorAction SilentlyContinue;"
          r"if($s){$s.CounterSamples|%%{ ($_.InstanceName -replace '^.*engtype_','') + '=' + [math]::Round($_.CookedValue,1) } | Write-Output; Write-Output '--'}; Start-Sleep -Milliseconds 1000}" % (pid, pid))
    p = subprocess.Popen(['powershell', '-NoProfile', '-Command', ps], stdout=subprocess.PIPE, text=True)
    t0 = time.time(); acc = {}
    with open(path, 'a') as f:
        for line in p.stdout:
            if stop.is_set(): break
            line = line.strip()
            if line == '--':
                t = round(time.time() - T0, 1)
                for e, v in acc.items(): f.write('%s,%s,%.1f\n' % (t, e, v))
                f.flush(); acc = {}
            elif '=' in line:
                e, v = line.rsplit('=', 1)
                try: acc[e] = acc.get(e, 0) + float(v.replace(',', '.'))
                except ValueError: pass
    p.kill()
if __name__ == '__main__':
    run = sys.argv[1]; every = float(sys.argv[sys.argv.index('--every') + 1]) if '--every' in sys.argv else 1.0
    proc = sys.argv[sys.argv.index('--proc') + 1] if '--proc' in sys.argv else 'victory'
    logs = r'@WORK@\victory-cache\logs'
    pid = None
    for _ in range(600):
        pid = find_pid(proc)
        if pid: break
        time.sleep(1)
    if not pid: sys.exit('no process ' + proc)
    T0 = time.time(); stop = threading.Event()
    tp = os.path.join(logs, run + '.threads.csv'); gp = os.path.join(logs, run + '.gpu.csv')
    open(tp, 'w').write('t,tid,name,pct\n'); open(gp, 'w').write('t,engine,pct\n')
    threading.Thread(target=gpu_loop, args=(pid, gp, stop), daemon=True).start()
    prev = {}; last = time.time()
    with open(tp, 'a') as f:
        while find_pid(proc) == pid:
            now = time.time(); cur = {}
            for tid in tids(pid):
                v = times(tid)
                if v is not None: cur[tid] = v
            dt = (now - last) * 1000; t = round(now - T0, 1)
            if prev:
                tot = 0
                for tid, v in cur.items():
                    if tid in prev:
                        pct = (v - prev[tid]) / dt * 100; tot += pct
                        if pct >= 2: f.write('%s,%d,%s,%.1f\n' % (t, tid, names.get(tid, '-'), pct))
                f.write('%s,0,_TOTAL_%d_threads,%.1f\n' % (t, len(cur), tot)); f.flush()
            prev, last = cur, now
            time.sleep(every)
    stop.set()
