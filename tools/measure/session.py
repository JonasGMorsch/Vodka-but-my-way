"""12/27: ONE start of the game, many laps of the same route, a switch turned between two laps (LARP_PC_LIVE, render/live.rs). About 60 s a lap in place of 101, and both
ways see the same memory, files and clock. Waits for a free PC as laps.py does, writes its table into RUN_LOG.md.
usage: session.py <tag> <setting of ab_interleave> "<why>" "<name>:<A=1,B=2>" "<name>:" ... [--laps 8] [--day] [--now]     (order a b b a a b b a; what a variant does not name is as the setting says)"""
import sys,os,re,time,json,csv,subprocess,ctypes as C,statistics as st,argparse,collections,threading
S='@WORK@/victory-cache/scripts'; B='@WORK@/GTA6/PrivateBuildV6/'; LOG='@WORK@/runners/RUN_LOG.md'
a=argparse.ArgumentParser(); a.add_argument('tag'); a.add_argument('setting'); a.add_argument('why'); a.add_argument('--pmc',action='store_true'); a.add_argument('--trace',action='store_true'); a.add_argument('variants',nargs='+'); a.add_argument('--laps',type=int,default=8); a.add_argument('--day',action='store_true'); a.add_argument('--idle',type=int,default=120); a.add_argument('--now',action='store_true'); a.add_argument('--sheet',action='store_true',help='one frame of the last lap is written down (listing with WAIT notes); do not read numbers of that lap'); a=a.parse_args()
V=[(v.split(':',1)[0],[x for x in v.split(':',1)[1].split(',') if x]) for v in a.variants]; n=len(V)
WARM=n>1 and a.laps>=4   # (12/27: the first lap of a start is about 1 fps slower, whichever setting it has: q4 and q5 said opposite things for that. It is flown and not counted.)
order=[0] if WARM else []; NOTE=', the first to warm up, not in the averages' if WARM else ''
while len(order)<a.laps: order+=list(range(n))+list(range(n))[::-1]
order=order[:a.laps]
class LI(C.Structure): _fields_=[('s',C.c_uint),('t',C.c_uint)]
def idle(): i=LI(8,0); C.windll.user32.GetLastInputInfo(C.byref(i)); return ((C.windll.kernel32.GetTickCount()-i.t)&0xffffffff)/1000
def busy():
    o=subprocess.run(['tasklist','/NH','/FO','CSV'],capture_output=True,text=True,errors='replace').stdout.lower(); return next((x for x in('larp-134','vodka.exe','cargo.exe','rustc.exe','make-pack') if '"'+x in o),None)
say=lambda *x:print(time.strftime('%H:%M:%S'),*x,flush=True); told=None
while True:
    why=busy() or (None if a.now or idle()>=a.idle else 'somebody is at the PC')
    if not why: break
    if why!=told: say('waiting:',why); told=why
    time.sleep(5)
Z=B+'virage/virage-v0.7.3.post1-win-x64/tracks/zones/'; src=open(Z+('fast-drive-short-day' if a.day else 'fast-drive-short')+'.toml').read(); m=re.search(r'\[\[passes\]\].*?(?=\n\[path\])',src,re.S)
track=f'session-{a.laps}'; one=m[0].rstrip(); open(Z+track+'.toml','w').write(src.replace(m[0],'\n\n'.join(re.sub(r'name = "[^"]*"',f'name = "lap{i+1}"',one) for i in range(a.laps))+'\n'))
live=B+'logs/live-'+a.tag+'.txt'
def turn(i): open(live+'.new','w').write('\n'.join(V[order[i]][1])+'\n'); os.replace(live+'.new',live)
turned=[time.time(),180,1]; turn(0); os.environ['LARP_PC_LIVE']=live; sheet=B+'logs/sheet-'+a.tag; asked=[0]
if a.sheet: os.environ['LARP_PC_RENDER_SHEET']=sheet
q=C.c_int64(); C.windll.kernel32.QueryPerformanceCounter(C.byref(q)); utc0,qpc0=time.time(),q.value
old=set(os.listdir(B+'benchmarks')); secs=40+62*a.laps; say(a.laps,'laps in one start, about',secs,'s')
p=subprocess.Popen([sys.executable,S+'/guard.py',str(secs),'powershell','-NoProfile','-ExecutionPolicy','Bypass','-File',B+'bin/ab_interleave.ps1','-Order',a.setting,'-Tag',a.tag,'-Track',track]+(['-PmcTrace'] if a.pmc else ['-Trace'] if a.trace else []),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors='replace')
early=False; ended=[0]
def k_since(n):   # once, right behind a lap's end
    if ended[0]==n: return False
    ended[0]=n; return True
def stop_game():   # the window is asked to close, as a click on its cross does; again while it is still starting (q6 flew on for 7 minutes)
    for _ in range(20):
        subprocess.run(['taskkill','/IM','larp-134-v6.exe'],capture_output=True); time.sleep(3)
        if 'larp-134-v6' not in subprocess.run(['tasklist'],capture_output=True,text=True,errors='replace').stdout: return
out=[]; threading.Thread(target=lambda:out.extend(p.stdout),daemon=True).start(); run=None; at=0; seen=0
while p.poll() is None:
    if not run: run=next(iter(set(os.listdir(B+'benchmarks'))-old),None)
    f=run and B+'benchmarks/'+run+'/scenario.jsonl'
    if f and os.path.exists(f) and os.path.getsize(f)!=at:
        at=os.path.getsize(f); k=open(f,encoding='utf8').read().count('"event":"finish","name":"flyover"')
        if k!=seen and k<a.laps: seen=k; turn(k); turned[:]=[time.time(),3,turned[2]+(V[order[k]]!=V[order[k-1]] or 0)]; say('lap',k+1,V[order[k]][0])
    # (12/27: two sessions compared a build with itself, because the switches never reached the game. The game has to say each turn in its log, or it ends here.)
    if run and len(V)>1 and time.time()-turned[0]>turned[1]:
        try: said=[l for l in open(B+'benchmarks/'+run+'/victory.log',encoding='utf8',errors='replace') if 'live switches: ' in l]
        except OSError: said=[]
        if len(said)>=turned[2]: turned[1]=1e9; say('the game says:',said[-1].split('live switches: ')[1].strip() or '(as it was)')
        else: say('failed: the game says nothing of the switches; ended'); stop_game(); p.wait(90); sys.exit(1)
    if a.sheet and seen==a.laps-1 and not asked[0]: asked[0]=time.time()
    if asked[0]>1 and time.time()-asked[0]>25: open(sheet+'.ask','w').close(); asked[0]=1; say('one frame is written down:',sheet)
    # (12/27: the owner came back to a game that ran on for ten laps. Somebody at the keys during a lap: it ends with that lap, and what was flown is kept.)
    if not a.now and f and os.path.exists(f) and seen and idle()<20 and k_since(seen):
        say('somebody is back: the session ends here'); early=True; stop_game(); break
    time.sleep(.3)
if early:
    try: p.wait(90)
    except subprocess.TimeoutExpired: pass
elif p.returncode or not run: say('failed:',''.join(out)[-800:]); sys.exit(1)
D=B+'benchmarks/'+run+'/'; ev=[json.loads(l) for l in open(D+'scenario.jsonl',encoding='utf8') if l.strip()]; hz=ev[0]['qpc_hz']; L=[]; b=None
for x in ev:
    if x['event']=='phase' and x['name']=='flight': b=x['qpc_ticks']
    if x['event']=='finish' and x['name']=='flyover' and b: L.append((b,x['qpc_ticks'])); b=None
P=list(csv.DictReader(open(D+'presents.csv',encoding='utf8'))); K=[]
c=B+f'logs/cpu-{a.tag}-1-{a.setting}.csv'
if os.path.exists(c):
    for l in open(c,encoding='utf-8-sig'):
        t=l.split(',')
        if t[0].isdigit(): K.append((int(t[0]),int(t[2])))
def cpu(t): return next((x[1]+(t-x[0])*(y[1]-x[1])/(y[0]-x[0]) for x,y in zip(K,K[1:]) if x[0]<=t<=y[0]),None)
utc=lambda t:utc0+(t-qpc0)/1e7; card=[]; held=[]
from datetime import datetime,timezone
def when(l):
    m=re.match(r'(\S+?)(\.\d+)?Z',l); return datetime.fromisoformat(m[1]).replace(tzinfo=timezone.utc).timestamp()+float('0'+(m[2] or '.0')) if m else 0
for l in open(D+'victory.log',encoding='utf8',errors='replace'):
    if "card's time per frame over" in l:
        m=re.search(r'over (\d+) frames.*?worked ([\d.]+) ms of ([\d.]+)',l); m and card.append((when(l),int(m[1]),float(m[2]),float(m[3])))
    elif 'meanwhile, all threads together' in l:
        m=re.search(r'was over at (\d+):(\d+):([\d.]+)',l); day=when(l)//86400*86400; t=day+int(m[1])*3600+int(m[2])*60+float(m[3]); held.append((t,l.split('all threads together')[1]))
low=lambda v,f:1000*max(1,int(len(v)*f))/sum(sorted(v,reverse=True)[:max(1,int(len(v)*f))]); R=[]
L=[(b,e) for b,e in L if sum(b<=int(r['qpc_ticks'] or 0)<e for r in P)>100]
for i,(b,e) in enumerate(L):
    rows=[r for r in P if b<=int(r['qpc_ticks'])<e]; sc=collections.Counter(r['swap_chain'] for r in rows).most_common(1)[0][0]; t=[int(r['qpc_ticks']) for r in rows if r['swap_chain']==sc]
    iv=[(y-x)*1000/hz for x,y in zip(t,t[1:])]; r=[iv[j]+iv[j+1] for j in range(0,len(iv)-1,2)]; u,v=utc(b),utc(e); w=[x for x in card if u+5<=x[0]<=v]; k=sum(x[1] for x in w) or 1; H=collections.Counter()
    for t1,s in held:
        if u<=t1<=v:
            for name,ms in re.findall(r"[:,] ([a-zA-Z ']+?) ([\d.]+) ms",s): H[name]+=float(ms)
    x,y=cpu(b),cpu(e); R.append(dict(v=V[order[i]][0],fps=1000*len(r)/sum(r),l1=low(r,.01),l01=low(r,.001),mx=max(r),g50=sum(z>50 for z in r),cpu=(y-x)/1e4/len(r) if x and y else None,w=sum(z[1]*z[2] for z in w)/k,g=sum(z[1]*z[3] for z in w)/k,held=', '.join('%s %.0f'%z for z in H.most_common(3))))
f=lambda x,d=1:'-' if x is None else f'{x:.{d}f}'
T=[f'\n### {time.strftime("%Y-%m-%d %H:%M")} local: session {a.tag}, {len(R)} laps in one start{NOTE} (written by session.py), setting {a.setting}, run {run}: {a.why}','| lap | variant | fps | 1% | 0.1% | longest | >50 | CPU ms | card works | with gaps | in the long frames (ms, all threads) |','|'+'---|'*11]
T+=[f"| {i} | {r['v']} | {f(r['fps'])} | {f(r['l1'])} | {f(r['l01'])} | {f(r['mx'])} | {r['g50']} | {f(r['cpu'],0)} | {f(r['w'])} | {f(r['g'])} | {r['held']} |" for i,r in enumerate(R,1)]
for name,sets in V:
    q=[r for i,r in enumerate(R) if r['v']==name and not(WARM and i==0)]
    if not q: continue
    m=lambda k:(lambda z:st.mean(z) if z else None)([r[k] for r in q if r[k] is not None])
    T.append(f"- **{name}** ({', '.join(sets) or 'as it is'}; {len(q)} laps): fps {f(m('fps'),2)}, 1% {f(m('l1'))}, 0.1% {f(m('l01'))}, longest {f(m('mx'))} (worst {f(max(r['mx'] for r in q))}), >50 {sum(r['g50'] for r in q)}, CPU {f(m('cpu'),0)} ms, card {f(m('w'),2)} + {f((m('g') or 0)-(m('w') or 0),2)} ms")
open(LOG,'a',encoding='utf8').write('\n'.join(T)+'\n'); print('\n'.join(T))
