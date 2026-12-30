"""12/27: ONE start on still-check: the screen is recorded while a live switch goes on and off every 2 s. Writes shots/<tag>.mkv (its time is seconds since the start noted in logs/still-<tag>.json) and the
switch's times. usage: still_run.py <tag> <row> <switch> <off> <on> [always=A=1,...]"""
import sys,os,time,json,subprocess,threading
tag,row,sw,off,on=sys.argv[1:6]; always=[x for x in (sys.argv[6] if len(sys.argv)>6 else '').split(',') if x]
B='@WORK@/GTA6/PrivateBuildV6/'; O='@WORK@/victory-cache/'; live=B+f'logs/live-{tag}.txt'
def turn(v): open(live+'.new','w').write('\n'.join(always+[f'{sw}={v}'])+'\n'); os.replace(live+'.new',live)
turn(off); os.environ['LARP_PC_LIVE']=live; old=set(os.listdir(B+'benchmarks')); base=time.time()
p=subprocess.Popen([sys.executable,O+'scripts/guard.py','280','powershell','-NoProfile','-ExecutionPolicy','Bypass','-File',B+'bin/ab_interleave.ps1','-Order',row,'-Tag',tag,'-Track','still-check'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors='replace')
out=[]; threading.Thread(target=lambda:out.extend(p.stdout),daemon=True).start(); run=None; T=[]; r=None; k=0; due=0
while p.poll() is None:
    run=run or next(iter(set(os.listdir(B+'benchmarks'))-old),None); f=run and B+'benchmarks/'+run+'/scenario.jsonl'
    ev=open(f,encoding='utf8').read() if f and os.path.exists(f) else ''
    fly='"name":"flight"' in ev
    if fly and not r:   # (only the game's own time in the world is recorded)
        r=subprocess.Popen(['ffmpeg','-y','-loglevel','error','-filter_complex',f"ddagrab=output_idx=0:framerate=60:draw_mouse=0,hwdownload,format=bgra,setpts='(RTCTIME-{int(base*1e6)})/(TB*1000000)',format=yuv420p",'-fps_mode','passthrough','-c:v','libx264','-preset','ultrafast','-crf','12','-threads','10',O+f'shots/{tag}.mkv'],stdin=subprocess.PIPE,stderr=open(O+f'logs/still-{tag}-ffmpeg.txt','w'))
    if fly and time.time()>=due: v=(off,on)[k%2]; turn(v); T.append((time.time()-base,v)); k+=1; due=time.time()+2
    if r and ev.count('"event":"finish","name":"flyover"')>=2 and r.poll() is None: r.communicate(b'q')
    time.sleep(.05)
if r and r.poll() is None: r.communicate(b'q')
json.dump({'base':base,'turns':T,'run':run,'on':on,'off':off},open(O+f'logs/still-{tag}.json','w')); print('exit',p.returncode,run,len(T),'turns',os.path.getsize(O+f'shots/{tag}.mkv')>>20 if r else 'NO RECORDING','MB'); print(''.join(out)[-300:] if p.returncode else '')
