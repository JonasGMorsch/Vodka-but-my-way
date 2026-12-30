"""One Hustler drive, watched (12/26): ends with the game, or at once on a failure line, a silent log or too long a run. Then prints its numbers.
usage: py -3.11 -I hdrive.py <name> [normal seconds=200] [drive.ps1 arguments...]"""
import subprocess,sys,time,os,re
name=sys.argv[1]; normal=float(sys.argv[2]) if len(sys.argv)>2 else 200; H='@WORK@/runners/hustler/run/'; log=H+'own/logs/%s.log.err'%name; t0=time.time()
say=lambda *a:print('%4.0f s'%(time.time()-t0),*a,flush=True)
BAD=re.compile(rb'device removed|DEVICE_REMOVED|DEVICE_HUNG|panicked|the card is lost|scene: lost|access violation',re.I)
p=subprocess.Popen(['powershell','-NoProfile','-ExecutionPolicy','Bypass','-File',H+'drive.ps1','-Name',name]+sys.argv[3:],stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
at=0; quiet=time.time(); why=None; bad=None; seen=0; clean=lambda b:re.sub(r'\x1b\[[0-9;]*m','',b.decode('utf-8','replace'))
while p.poll() is None:
    time.sleep(1); n=os.path.getsize(log) if os.path.exists(log) else 0
    if n>at:
        with open(log,'rb') as f: f.seek(at); new=f.read()
        at=n; quiet=time.time()
        for l in new.split(b'\n'):
            if b'scene:' in l: say(clean(l)[28:260])
            if not bad and BAD.search(l): bad=time.time(); say('FAILURE LINE:',clean(l)[:400])
    if bad and time.time()-bad>8: why='failure line'
    elif time.time()-quiet>60 and n: why='log silent for 60 s'
    elif time.time()-t0>1.5*normal+30: why='takes too long'
    if why: say('STOPPED:',why); subprocess.run(['taskkill','/F','/IM','hustler.exe'],capture_output=True); break
try: print(p.communicate(timeout=30)[0].decode('utf-8','replace')[-400:])
except subprocess.TimeoutExpired: p.kill()
subprocess.run(['powercfg','/setacvalueindex','SCHEME_CURRENT','SUB_PROCESSOR','PERFBOOSTMODE','2']); subprocess.run(['powercfg','/setactive','SCHEME_CURRENT'])
time.sleep(5)
if not why: subprocess.run([sys.executable,'-I',os.path.join(os.path.dirname(__file__),'hustler_pace.py'),name])
