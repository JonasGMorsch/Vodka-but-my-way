"""Looks for a fault in the picture (12/26): plays a COPY of the live save with V8's own manual.ps1 (12/27), takes pictures, closes the game. Never touches the save.
usage: hunt_picture.py <name> <exe in bin> [--res 3840x2160] [--env A=1;B=2] [--stay 45] [--sheet]
Out: @WORK@/victory-cache/shots-hunt/<name>/ (jpg, contact sheets, log). Refuses while a game is open."""
import argparse,os,re,shutil,subprocess,sys,time,hashlib
a=argparse.ArgumentParser(); a.add_argument('name'); a.add_argument('exe'); a.add_argument('--res',default=''); a.add_argument('--arg',default=''); a.add_argument('--shots',type=int,default=4); a.add_argument('--least',type=int,default=2500); a.add_argument('--keys',default=''); a.add_argument('--env',default=''); a.add_argument('--stay',type=int,default=45); a.add_argument('--sheet',action='store_true'); a.add_argument('--plain',action='store_true'); a=a.parse_args()
R='@WORK@/'; B=R+'GTA6/PrivateBuildV8/bin/'; LIVE='@DATA@/7952987A'; O=R+'victory-cache/shots-hunt/'+a.name+'/'; DATA=R+'victory-cache/shots-hunt/data'
pid=lambda:(re.search(r'larp-134-v6\.exe\s+(\d+)',subprocess.run(['tasklist'],capture_output=True,text=True).stdout) or [0,0])[1]
if pid(): sys.exit('a game is open: nothing started')
sha=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest()[:8].upper()
tree=lambda d:{os.path.relpath(os.path.join(r,f),d):sha(os.path.join(r,f)) for r,_,fs in os.walk(d) for f in fs}
before=tree(LIVE); os.makedirs(O,exist_ok=True)
if os.path.isdir(DATA): shutil.rmtree(DATA)
shutil.copytree(LIVE,DATA+'/7952987A')
s=open(B+'manual.ps1',encoding='utf-8-sig').read().replace('$bin = $PSScriptRoot','$bin = "%s"'%B.rstrip('/').replace('/','\\'))
def rep(x,y):
    global s
    assert s.count(x)==1,(s.count(x),x); s=s.replace(x,y)
rep("$env:LARP_DATA_DIR       = '@DATA@'","$env:LARP_DATA_DIR       = '%s'"%DATA.replace('/','\\'))
extra="$env:LARP_AUTO_ENTER = '1'\n"+(f"$env:LARP_PC_RENDER_SHEET = '{O}sheet'\n" if a.sheet else '')+''.join("$env:%s = '%s'\n"%tuple(x.split('=',1)) for x in a.env.split(';') if '=' in x)
# --plain (12/27): none of our tuning settings, for builds of others; --env comes after it.
if a.plain: extra="$keep='GAME_DIR CACHE_DIR SHADER_REPLACE DATA_DIR RESOLUTION LOG FSR_PATH XESS_PATH MODS_DIR MODS_DIR_ONLY DISPLAY UPSCALER_SCALE'.Split(' ')\nGet-ChildItem env:LARP_* | Where-Object { $keep -notcontains $_.Name.Substring(5) } | ForEach-Object { Remove-Item \"env:$($_.Name)\" }\n$env:LARP_CACHE_GC = '0'\n"+extra
i=s.index('$log = "logs'); s=s[:i]+extra+s[i:]
rep('$log = "logs\\v8-manual-$stamp.log"','$log = "logs\\v8-hunt-$stamp.log"'); s=s.replace('-IntervalSec','-IntervalSec')
t=O+'start.ps1'; open(t,'w',encoding='utf-8-sig').write(s)
t0=time.time(); p=subprocess.Popen(['powershell','-NoProfile','-ExecutionPolicy','Bypass','-File',t,'-Exe',a.exe,'-LogLevel','info']+(['-Resolution',a.res] if a.res else [])+a.arg.split(),stdout=open(O+'start.txt','w'),stderr=subprocess.STDOUT)
say=lambda *x:print('%4.0f s'%(time.time()-t0),*x,flush=True)
def log():
    L=[R+'GTA6/PrivateBuildV8/logs/'+f for f in os.listdir(R+'GTA6/PrivateBuildV8/logs') if f.startswith('v8-hunt-') and f.endswith('.log')]
    L=[f for f in L if os.path.getmtime(f)>=t0-5]; return max(L,key=os.path.getmtime) if L else None
def shot(n): subprocess.run(['powershell','-NoProfile','-ExecutionPolicy','Bypass','-File',R+'victory-cache/scripts/hunt_shot.ps1','-Out',f'{O}{a.name}-{n}.jpg'],capture_output=True)
world=None
try:
    while p.poll() is None and time.time()-t0<300:
        time.sleep(2); L=log()
        if not L: continue
        x=open(L,encoding='utf-8',errors='replace').read()
        m=[]; q=re.findall(r'direct: [\d.]+ fps.*?, (\d+) draws a frame',x); m=[(0,9999)] if q and int(q[-1])>a.least else []
        n=re.findall(r'(\d+) draws/frame',x)
        if (m and int(m[-1][1])>7500) or (n and int(n[-1])>a.least): world=time.time(); say('in the world'); break
        if 'panicked' in x: say('it panicked'); break
        if time.time()-t0>240 and re.search(r'direct: [\d.]+ fps',x): world=time.time(); say('long enough, pictures anyway'); break
    if world:
        for k in range(a.shots):
            time.sleep(a.stay/a.shots); shot(k+1); say('picture',k+1)
        if a.sheet:
            open(O+'sheet.ask','w').close(); time.sleep(20); say('sheets:',len([f for f in os.listdir(O) if f.startswith('sheet-')]))
finally:
    q=pid()
    if q: subprocess.run(['taskkill','/PID',q],capture_output=True)
    for _ in range(30):
        if not pid(): break
        time.sleep(1)
    if pid(): subprocess.run(['taskkill','/F','/PID',pid()],capture_output=True); say('had to be ended')
    try: p.wait(60)
    except subprocess.TimeoutExpired: say('start script still there')
    if log(): shutil.copy(log(),O)
    say('installed exe',sha(B+'larp-134-v6.exe'),'| live save as before:',tree(LIVE)==before,'| pictures',len([f for f in os.listdir(O) if f.endswith('.jpg')]))
