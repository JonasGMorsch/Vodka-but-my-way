# the card's time of single programs, by setting, over the loop's newest runs
import re,os,collections as C,statistics as S,sys
W='@WORK@/GTA6/PrivateBuildV8/cache/loop-fly/work/'
N={l.split()[0]:l.split(None,2)[2].strip() for l in open('@WORK@/victory-cache/shader-names.txt',encoding='utf8') if len(l.split())>2}
logs=sorted((f for f in os.listdir(W+'logs') if re.match(r't.*-(ours|probes|vmain|v114)\.log$',f)),key=lambda f:os.path.getmtime(W+'logs/'+f))
import time
logs=[f for f in logs if time.time()-os.path.getmtime(W+'logs/'+f)<5400]
R=C.defaultdict(list); E=C.defaultdict(list)
for f in logs:
    t=open(W+'logs/'+f,encoding='utf-8',errors='replace').read(); m=re.search(r'complete: (\S+)[\\/]run\.json',t); k=f[:-4].rsplit('-',1)[1]
    if not m: print(f,'no run'); continue
    v=open(m[1]+'/victory.log',encoding='utf-8',errors='replace').read(); E[k].append((len(re.findall(r' ERROR ',v)),len(re.findall(r'stood still',v)),len(re.findall('panicked|device removed|DEVICE_REMOVED',v))))
    r=re.findall(r"the card's time per frame over 300 frames.*",v)[-10:]
    if r:
        T=C.Counter()
        for l in r:
            for ms,h in re.findall(r'\| ([\d.]+) ms \([\d.]+x\) cs=([0-9a-f]{16})',l): T[h]+=float(ms)/len(r)
        T['work']=sum(float(re.search(r'worked ([\d.]+) ms',l)[1]) for l in r)/len(r); R[k].append(T)
print({k:v for k,v in E.items()},'(errors, pauses, lost)')
for h in ('f22a76fcb967ee59','6d7fe7745ab9c6d8','a53a7977fe762268','work'):
    print(N.get(h,h)[:70],{k:[round(t[h],3) for t in v] for k,v in R.items()})
