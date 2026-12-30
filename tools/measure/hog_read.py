"""Flights with another program taking card memory in every lap (12/30, hog-fly.ps1): the 60 s from each hold on, by setting. usage: py -3.11 -I hog_read.py <how many starts back> <switch>"""
import sys,re,json,csv,time,ctypes,datetime as D
W='@WORK@/GTA6/PrivateBuildV8/cache/loop-fly/work/'; n,sw=int(sys.argv[1]),sys.argv[2]; A={}
q=ctypes.c_int64(); ctypes.windll.kernel32.QueryPerformanceCounter(ctypes.byref(q)); now=D.datetime.now(D.timezone.utc); day=now.hour*3600+now.minute*60+now.second+now.microsecond/1e6
low=lambda v,s:1000/(sum(v[:max(1,int(len(v)*s))])/max(1,int(len(v)*s)))
for r in list(csv.reader(open(W+'logs/starts.csv',encoding='utf-8',errors='replace')))[-n:]:
    run,words=r[2],r[5]; on=(re.search(sw+r'=(\S*)',words) or ['','?'])[1]; d=W+'runs/'+run
    try: H=[tuple(map(float,x.split('-'))) for x in open(d+'/holds.txt').read().split()]
    except OSError: print(run[-8:],sw,on,'no holds'); continue
    P=[l.split(',')[0] for l in open(d+'/presents.csv').read().split('\n')[1:] if l]; P=[int(p) for p in P]; hz=1e7; at=lambda k:(day-(q.value-k)/hz)%86400
    T=[(at(P[i]),(P[i+2]-P[i])/hz*1000) for i in range(0,len(P)-2,2)]
    for a,b in H:
        v=sorted((x for t,x in T if a-1<=t<=a+60),reverse=True); s=[x for x in v if x>150]
        if len(v)>50: A.setdefault(on,[]).append(v); print('%s %s=%s hold at %.0f: %.1f fps, 1%% low %.1f, longest %.0f ms, stops %d with %.1f s, over 50 ms %d'%(run[-8:],sw,on,a,1000*len(v)/sum(v),low(v,.01),v[0],len(s),sum(s)/1000,sum(x>50 for x in v)))
    K={}
    for l in open(d+'/victory.log',encoding='utf-8',errors='replace'):
        m=re.search(r'stood still: frame (\d+) took .*?together: (.+?) ([\d.]+) ms',l)
        if m and int(m[1])>1500: K[m[2]]=K.get(m[2],0)+1
    print('   first causes:',K,'| errors',open(d+'/victory.log',encoding='utf-8',errors='replace').read().count(' ERROR '))
for k,v in A.items():
    s=[sum(x for x in y if x>150)/1000 for y in v]; print('== %s=%s: %d holds; stops %.1f s a hold (%s), longest %.0f ms, 1%% low %.1f, fps %.1f'%(sw,k,len(v),sum(s)/len(s),' '.join('%.1f'%x for x in s),max(y[0] for y in v),sum(low(y,.01) for y in v)/len(v),sum(1000*len(y)/sum(y) for y in v)/len(v)))
