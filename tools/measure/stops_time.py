"""When the stops of a play session came (12/30): by ten minutes, and in clusters. usage: py -3.11 -I stops_time.py <log> [...]"""
import re,sys,collections as C,datetime as D
for f in sys.argv[1:]:
    L=[l for l in open(f,encoding='utf-8',errors='replace')]
    st=[l[:26] for l in L if re.match(r'2026-\d\d-\d\dT',l)]
    if not st: print(f,'no times'); continue
    p=lambda s:D.datetime.fromisoformat(s[:26]); a,b=p(st[0]),p(st[-1]); S=[]
    for l in L:
        m=re.search(r'stood still: frame (\d+) took ([\d.]+) ms',l)
        if m and int(m[1])>=1500: S.append((p(l[:26]),int(m[1]),float(m[2]),l))
    print('==',f.split('/')[-1],'%.0f minutes, %d stops, %.2f a minute'%((b-a).total_seconds()/60,len(S),len(S)/max(1,(b-a).total_seconds()/60)))
    by=C.Counter(int((s[0]-a).total_seconds()//600) for s in S); print('   by ten minutes:',' '.join(str(by[i]) for i in range(int((b-a).total_seconds()//600)+1)))
    n=0; last=None
    for s in S:
        if last is None or (s[0]-last).total_seconds()>15: n+=1
        last=s[0]
    into=[float(m[1]) for s in S for m in [re.search(r'making what is drawn into ([\d.]+) ms',s[3])] if m]
    print('   clusters (15 s apart): %d | stops with render targets made: %d, %.1f s of threads'%(n,len(into),sum(into)/1000))
