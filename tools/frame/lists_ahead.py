"""Is the next frame's work at the card when the upscaling runs? L frame queue begun closed handed from to first last thread (us)."""
import sys,collections as C,statistics as S
F=C.defaultdict(list); rows=[]
for l in open('lists.txt'):
    if l[0]!='L': continue
    p=l.split(); f,q=int(p[1]),int(p[2]); v=[float(x) for x in p[3:8]]; rows.append((f,q,*v,p[8],p[9]))
fr=sorted({r[0] for r in rows}); fr=[f for f in fr if 200<f][-1800:-60]
for r in rows: F[r[0]].append(r)
dur=C.Counter(); n=0; A=C.defaultdict(list)
for f in fr:
    g=[r for r in F[f] if r[1]==0]; h=[r for r in F.get(f+1,[]) if r[1]==0]
    if len(g)<10 or len(h)<10: continue
    g.sort(key=lambda r:r[5]); h.sort(key=lambda r:r[5])
    long=max(g[-14:],key=lambda r:r[6]-r[5])   # (the list with the upscaling: the longest of the last ones)
    A['longest late list, ms'].append((long[6]-long[5])/1000); A['its place from the end'].append(len(g)-g.index(long)); A['behind it to the frame end, ms'].append((g[-1][6]-long[6])/1000)
    for k in (0,1,2,4,8,16,24): 
        if k<len(h): A['next frame list %2d handed in before (+) / after (-) the upscaling list begins, ms'%k].append((long[5]-h[k][4])/1000)
    A['frame on the card, ms'].append((g[-1][6]-g[0][5])/1000); A['handed in to begun, first list, ms'].append((h[0][5]-h[0][4])/1000)
for k,v in A.items(): v.sort(); print('%-92s median %7.2f  10%% %7.2f  90%% %7.2f'%(k,S.median(v),v[len(v)//10],v[-len(v)//10]))
