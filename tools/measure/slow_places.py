"""12/27: are the slow frames of laps at the same places of the route (heavy scenes) or anywhere (interruptions)? Real frames: pairs of presents. usage: slow_places.py <benchmarks folder> [more]"""
import csv,sys,glob,os,collections as C,numpy as np
B='@WORK@/GTA6/PrivateBuildV6/benchmarks/'; laps=[]
for f in sys.argv[1:]:
    by=C.defaultdict(list)
    for r in csv.DictReader(open(B+f+'/frames.csv')):
        if r['frametime_ms']: by[r['pass']].append((float(r['elapsed_seconds']),float(r['frametime_ms'])))
    for k,v in by.items():
        t0=v[0][0]; a=np.array(v); best=min((0,1),key=lambda o:np.var((a[o::2,1][:len(a)//2-1]+a[o+1::2,1][:len(a)//2-1])))
        n=(len(a)-best)//2; real=a[best:best+2*n].reshape(n,2,2).sum(1)[:,1]; at=a[best:best+2*n].reshape(n,2,2)[:,1,0]-t0
        if n>1000: laps.append((f[-8:]+'/'+k,at,real))
print(len(laps),'laps;',' '.join('%.1f'%(1000/x[2].mean()) for x in laps))
end=min(x[1][-1] for x in laps); step=.25; edges=np.arange(0,end,step); M=[]
for n,at,r in laps:
    i=np.digitize(at,edges)-1; M.append([np.median(r[i==k]) if (i==k).any() else np.nan for k in range(len(edges)-1)])
M=np.array(M); place=np.nanmedian(M,0); q=np.nanpercentile(place,[50,90,97]); print('the route itself (median of all laps for each quarter second): %.1f ms, 90%% %.1f, 97%% %.1f, heaviest %.1f'%(*q,np.nanmax(place)))
heavy=[(round(edges[k],1),round(place[k],1)) for k in np.argsort(-place)[:12]]; print('heaviest places (s, ms):',sorted(heavy))
T=C.Counter(); ex=[]
for n,at,r in laps:
    s=np.argsort(-r)[:max(1,len(r)//100)]
    for j in s:
        k=min(int(at[j]/step),len(place)-1); p=place[k]; over=r[j]-p
        T['scene' if over<2.5 else 'some 2.5-6 ms' if over<6 else 'spike over 6 ms']+=1; ex.append((r[j],over,at[j]))
tot=sum(T.values()); print('slowest 1%% of frames: %d; %s'%(tot,', '.join('%s %.0f%%'%(k,100*v/tot) for k,v in T.most_common())))
ex=np.array(ex); print('they take %.1f ms, of it the place %.1f and %.1f on top'%(ex[:,0].mean(),(ex[:,0]-ex[:,1]).mean(),ex[:,1].mean()))
h=np.histogram(ex[:,2],np.arange(0,end+2,2))[0]; print('where (2 s each):',' '.join(map(str,h)))
# neighbours: does a slow frame come with a fast one behind it (paid back) or alone
nb=[]
for n,at,r in laps:
    m=np.convolve(r,np.ones(9)/9,'same')
    for j in np.argsort(-r)[:len(r)//100]:
        if 2<j<len(r)-3: nb.append((r[j-1]-m[j],r[j]-m[j],r[j+1]-m[j]))
print('frame before, itself, behind, against the 9 around: %.1f %.1f %.1f ms'%tuple(np.mean(nb,0)))
