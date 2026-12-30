"""A flight with another program taking card memory (12/30): long frames while it had it against the rest. usage: py -3.11 -I browser_read.py <run folder> <seconds from>-<seconds to> [...] --zero <HH:MM:SS UTC of the start>"""
import sys,re,json,datetime as D,collections as C
a=sys.argv; run=a[1]; z=a.index('--zero'); zero=a[z+1]; W=[tuple(map(float,x.split('-'))) for x in a[2:z]]
L=open(run+'/victory.log',encoding='utf-8',errors='replace').read().split('\n'); day=next(l[:10] for l in L if re.match(r'\d{4}-',l)); t0=D.datetime.fromisoformat(day+'T'+zero)
sec=lambda s:(D.datetime.fromisoformat(s[:26])-t0).total_seconds()
ev=[json.loads(x) for x in open(run+'/scenario.jsonl') if x.strip()]; hz=ev[0]['qpc_hz']; P=[int(l.split(',')[0]) for l in open(run+'/presents.csv').read().split('\n')[1:] if l]
B=[];b=None
for e in ev:
    if e['event']=='phase' and e['name']=='flight': b=e['qpc_ticks']
    elif e['event']=='finish' and b: B.append((b,e['qpc_ticks'])); b=None
# the log's clock against the counter: the game's own lines "was over at" cannot say; the boundary is taken from this PC now
import time,ctypes
q=ctypes.c_int64(); ctypes.windll.kernel32.QueryPerformanceCounter(ctypes.byref(q)); now=D.datetime.now(D.timezone.utc).replace(tzinfo=None); at=lambda k:(now-D.timedelta(seconds=(q.value-k)/hz)-t0).total_seconds()
F={True:[],False:[]}
for x,y in B:
    v=[p for p in P if x<=p<=y]
    for i in range(0,len(v)-2,2): F[any(s<=at(v[i])<=e for s,e in W)].append((v[i+2]-v[i])/hz*1000)
for k,n in((False,'without'),(True,'with the other program')):
    v=sorted(F[k],reverse=True)
    if v: print('%s: %.0f s, %.1f fps, 1%% low %.1f, 0.1%% low %.1f, longest %.0f ms, over 50 ms %.1f a minute, over 150 ms %d'%(n,sum(v)/1000,1000*len(v)/sum(v),1000/(sum(v[:max(1,len(v)//100)])/max(1,len(v)//100)),1000/(sum(v[:max(1,len(v)//1000)])/max(1,len(v)//1000)),v[0],60000*sum(x>50 for x in v)/sum(v),sum(x>150 for x in v)))
M=[(sec(l[:26]),*map(int,m.groups())) for l in L for m in [re.search(r'(\d+) of (\d+) MiB on the card, (\d+) beside',l)] if m and re.match(r'\d{4}-',l)]
for s,e in W: print('memory %.0f-%.0f s:'%(s,e),' '.join('%.0f:%d/%d+%d'%m for m in M if s-15<=m[0]<=e+25))
for l in L:
    m=re.search(r'stood still: (frame (\d+) took .*)',l)
    if m and int(m[2])>1500: print('stop at %.0f s: %s'%(sec(l[:26]),m[1][:330]))
