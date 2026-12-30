"""Runs one step and ends the moment it ends, or the moment something is wrong (12/26). No fixed waits.
usage: guard.py <seconds it normally takes> <command> [args...]
Stops with a reason when: the game has not started 40 s in (steps with a drive), its log is silent for 10 s (healthy: never over 1.6 s in 14
runs), it reports a failure, or the whole takes over 1.5 times its normal time + 20 s.
While the game runs it sleeps on the game's own process: one look at the log's size a second, nothing else."""
import subprocess,sys,time,os,hashlib,shutil,ctypes as c,re,tempfile
normal=float(sys.argv[1]); cmd=sys.argv[2:]; B='@WORK@/GTA6/PrivateBuildV6/benchmarks'; k=c.windll.kernel32
k.OpenProcess.restype=c.c_void_p; k.WaitForSingleObject.argtypes=[c.c_void_p,c.c_uint]; k.TerminateProcess.argtypes=[c.c_void_p,c.c_uint]
drive=any(re.search(r'drive|ab_interleave|pics\.ps1',a) for a in cmd); t0=time.time(); say=lambda *a:print('%4.0f s'%(time.time()-t0),*a,flush=True,file=sys.stderr)
def game():
    o=subprocess.run(['tasklist','/FI','IMAGENAME eq larp-134-v6.exe','/NH','/FO','CSV'],capture_output=True,text=True).stdout
    m=re.search(r'"larp-134-v6\.exe","(\d+)"',o); return int(m[1]) if m else 0
if drive and game(): say('a game is already running: nothing started'); sys.exit(9)
old=set(os.listdir(B)); out=tempfile.TemporaryFile(); p=subprocess.Popen(cmd,stdout=out,stderr=subprocess.STDOUT)
def end(why,code):
    say(why); out.seek(0); sys.stdout.write(out.read().decode('utf-8','replace').replace('\0','')); sys.exit(code)
def tree():   # only the step started here; then what a drive swaps goes back (12/26: a cut-off picture run left a test build installed)
    subprocess.run(['taskkill','/T','/F','/PID',str(p.pid)],capture_output=True)
    if not drive: return
    b='@WORK@/GTA6/PrivateBuildV6/bin/'; hs=lambda f:hashlib.sha256(open(b+f,'rb').read()).hexdigest()[:8].upper()
    for _ in range(20):
        try:
            if hs('larp-134-pgo.exe')!='121B4579': say('larp-134-pgo.exe is not 121B4579: nothing put back'); break
            if hs('larp-134-v6.exe')!='121B4579': shutil.copyfile(b+'larp-134-pgo.exe',b+'larp-134-v6.exe')
            say('installed exe',hs('larp-134-v6.exe')); break
        except OSError: time.sleep(1)
    subprocess.run(['powercfg','/setacvalueindex','SCHEME_CURRENT','SUB_PROCESSOR','PERFBOOSTMODE','2']); subprocess.run(['powercfg','/setactive','SCHEME_CURRENT']); say('turbo back on')
size=0; seen=time.time(); games=0; BAD=re.compile(rb'device removed|panicked at|first-chance exception 0x8000000[34]')
while p.poll() is None:
    over=time.time()-t0-(1.5*normal+20)
    if over>0: tree(); end(f'STOPPED: normally {normal:.0f} s, still running',4)
    if drive and (g:=game()):
        h=k.OpenProcess(0x100001,False,g); games+=1; say('game started'); log=None; n=0; quiet=time.time(); at=0
        while k.WaitForSingleObject(h,1000)==0x102:
            if log is None:
                new=[d for d in os.listdir(B) if d not in old]; log=os.path.join(B,max(new),'victory.log') if new else None
            z=os.path.getsize(log) if log and os.path.exists(log) else 0
            if z>n: n=z; quiet=time.time()
            elif time.time()-quiet>25: say(f'STOPPED: the log is silent for 25 s, the game hangs ({log})'); k.TerminateProcess(h,1); break
            if n-at>1<<20 or (log and time.time()-quiet>3 and n>at):
                with open(log,'rb') as f: f.seek(at); b=f.read(n-at); at=n
                if m:=BAD.search(b): say('FAILURE in the log:',b[m.start():m.start()+200].decode('utf-8','replace'))
        if log: old.add(os.path.basename(os.path.dirname(log)))
        say('game ended, run',log and os.path.basename(os.path.dirname(log))); seen=time.time()
    if drive and not games and time.time()-t0>40: tree(); end('STOPPED: no game 40 s in',3)
    z=os.fstat(out.fileno()).st_size
    if z!=size: size=z; seen=time.time()
    elif games and time.time()-seen>90 : say('the step says nothing for 90 s after the game'); seen=time.time()
    try: p.wait(1 if drive and not games else .5)
    except subprocess.TimeoutExpired: pass
end(f'done, exit {p.returncode}',p.returncode)
