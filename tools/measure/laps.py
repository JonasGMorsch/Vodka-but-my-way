"""12/26: laps that need nobody. Waits until the PC is free (no key or mouse for --idle seconds, no game, no compiler), drives one lap after the other, stops
between two laps while somebody is back, and writes the table of all numbers into RUN_LOG.md by itself. The one who works on V7 goes on coding meanwhile.
usage: laps.py <tag> <setting,setting,...> "<why, for the log>" [--idle 120] [--now] [--hours 8] [--extra "-Trace"]      settings: ab_interleave.ps1"""
import sys,os,re,time,subprocess,ctypes as C,statistics as st,argparse
S='@WORK@/victory-cache/scripts'; sys.path.insert(0,S); import metrics_direct as M
a=argparse.ArgumentParser(); a.add_argument('tag'); a.add_argument('order'); a.add_argument('why'); a.add_argument('--idle',type=int,default=120); a.add_argument('--now',action='store_true'); a.add_argument('--hours',type=float,default=8); a.add_argument('--day',action='store_true'); a.add_argument('--extra',default=''); a=a.parse_args()
B='@WORK@/GTA6/PrivateBuildV6/'; LOG='@WORK@/runners/RUN_LOG.md'
class LI(C.Structure): _fields_=[('s',C.c_uint),('t',C.c_uint)]
def idle(): i=LI(8,0); C.windll.user32.GetLastInputInfo(C.byref(i)); return ((C.windll.kernel32.GetTickCount()-i.t)&0xffffffff)/1000
def busy():
    o=subprocess.run(['tasklist','/NH','/FO','CSV'],capture_output=True,text=True,errors='replace').stdout.lower()
    return next((n for n in('larp-134','vodka.exe','cargo.exe','rustc.exe','make-pack') if '"'+n in o),None)
say=lambda *x:print(time.strftime('%H:%M:%S'),*x,flush=True)
end=time.time()+3600*a.hours; told=None
def free():
    global told
    while time.time()<end:
        why=busy() or (None if a.now or idle()>=a.idle else 'somebody is at the PC')
        if not why: return True
        if why!=told: say('waiting:',why); told=why
        time.sleep(10 if why=='somebody is at the PC' else 3)
    return False
def card(run):
    w=g=n=0
    for l in open(B+'benchmarks/'+run+'/victory.log',encoding='utf8',errors='replace'):
        m=re.search(r"card's time per frame over (\d+) frames.*?worked ([\d.]+) ms of ([\d.]+)",l) if "card's time per frame" in l else None
        if m and float(m[2])>=15: k=int(m[1]); n+=k; w+=k*float(m[2]); g+=k*float(m[3])
    return (w/n,g/n) if n else (0,0)
def held(run):
    T={}
    for l in open(B+'benchmarks/'+run+'/victory.log',encoding='utf8',errors='replace'):
        if 'meanwhile, all threads together' not in l or int(re.search(r'frame (\d+) took',l)[1])<700: continue
        for k,v in re.findall(r'[:,] ([a-zA-Z \']+?) ([\d.]+) ms',l.split('all threads together')[1]): T[k]=T.get(k,0)+float(v)
    return ', '.join('%s %.0f'%x for x in sorted(T.items(),key=lambda x:-x[1])[:3])
R=[]; order=a.order.split(','); say(len(order),'laps:',a.order)
for n,c in enumerate(order,1):
    if not free(): say('gave up waiting'); break
    told=None; tag=f'{a.tag}{n}'; before=set(os.listdir(B+'benchmarks')); say('lap',n,c)
    cmd=[sys.executable,S+'/guard.py','420' if 'race' in a.extra else '150','powershell','-NoProfile','-ExecutionPolicy','Bypass','-File',B+'bin/ab_interleave.ps1','-Order',c,'-Tag',tag,'-Track','fast-drive-day' if a.day else 'fast-drive-short']+a.extra.split()
    p=subprocess.run(cmd,capture_output=True,text=True,errors='replace'); new=sorted(set(os.listdir(B+'benchmarks'))-before)
    if p.returncode or not new: say('lap failed:',(p.stdout+p.stderr)[-500:]); R.append((c,None,'failed')); continue
    try: r=M.parse_run(new[-1],f'{tag}-1-{c}')
    except Exception as e: say('numbers missing:',e); R.append((c,None,'no numbers')); continue
    r['w'],r['g']=card(new[-1]); r['run']=new[-1]; r['held']=held(new[-1]); R.append((c,r,''))
    say('%s fps %.1f  1%% %.1f  0.1%% %.1f  longest %.0f  over 50: %s  CPU %s ms  card %.1f+%.1f ms  | %s'%(c,r['fps'],r['low1'],r['low01'],r['max'],r['gt50'],r.get('cpu_ms') and round(r['cpu_ms']),r['w'],r['g']-r['w'],r['held']))
ok=[(c,r) for c,r,_ in R if r]
if ok:
    f=lambda x,d=1:'-' if x is None else f'{x:.{d}f}'
    T=[f'\n### {time.strftime("%Y-%m-%d %H:%M")} local: laps {a.tag} (written by laps.py): {a.why}','| lap | setting | fps | 1% | 0.1% | longest | >50 | CPU ms | CPU W | load | busiest | GPU W | card works | with gaps | in the long frames (ms, all threads) | run |','|'+'---|'*16]
    for n,(c,r) in enumerate(ok,1): T.append(f"| {n} | {c} | {f(r['fps'])} | {f(r['low1'])} | {f(r['low01'])} | {f(r['max'])} | {r['gt50']} | {f(r.get('cpu_ms'),0)} | {f(r.get('cpu_w'),0)} | {f(r.get('cpu_load'),0)}% | {f(r.get('busiest'),0)}% | {f(r.get('gpu_w'),0)} | {f(r['w'])} | {f(r['g'])} | {r['held']} | {r['run'][-8:]} |")
    for c in dict.fromkeys(c for c,_ in ok):
        q=[r for d,r in ok if d==c]; m=lambda k:st.mean(r[k] for r in q if r.get(k) is not None) if any(r.get(k) is not None for r in q) else None
        T.append(f"- **{c}** ({len(q)}): fps {f(m('fps'))}, 1% {f(m('low1'))}, 0.1% {f(m('low01'))}, longest {f(m('max'))} (worst {f(max(r['max'] for r in q))}), CPU {f(m('cpu_ms'),0)} ms, card {f(m('w'),2)} + {f((m('g') or 0)-(m('w') or 0),2)} ms")
    open(LOG,'a',encoding='utf8').write('\n'.join(T)+'\n'); print('\n'.join(T[-len(set(c for c,_ in ok)):]))
