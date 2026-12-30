"""live_shots.py <new folder> <seconds after start> <seconds each> NAME=v[,NAME=v] ... : sets each line of switches in turn in live-dive.txt and takes a picture before the next (12/27)."""
import sys,time,subprocess,os,re
O,skip,each=sys.argv[1],float(sys.argv[2]),float(sys.argv[3]); S=sys.argv[4:]; L='@WORK@/victory-cache/live-dive.txt'; os.makedirs(O,exist_ok=True); open(L,'w').close()
while 'larp-134-v6' not in subprocess.run(['tasklist'],capture_output=True,text=True).stdout: time.sleep(.5)
t0=time.time()
for i,s in enumerate(S):
    d=t0+skip+i*each-time.time(); time.sleep(max(0,d)); open(L,'w').write('\n'.join(x for x in s.split(',') if '=' in x)+'\n'); time.sleep(each-1.2)
    n='%s/s%02d-%s.jpg'%(O,i,re.sub(r'[^A-Za-z0-9=]','_',s.replace('LARP_PC_',''))); subprocess.run(['powershell','-NoProfile','-ExecutionPolicy','Bypass','-File','@WORK@/victory-cache/scripts/hunt_shot.ps1','-Out',n],capture_output=True); print(n,flush=True)
