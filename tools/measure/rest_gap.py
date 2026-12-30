"""12/27: the main queue's stillness behind the ray builds, frame by frame: when the first ray list was ready, when the builds began and ended. usage: rest_gap.py <dxg.gz>"""
import sys,statistics as S
src=open('gap_whose.py',encoding='utf-8').read().split("E=sorted(")[0]; exec(src)
F=len(pres)/2; ray=min((c for c in iv if c!=m and 0.5<len(iv[c])/F<3.2 and tot[c]/1e3/F>1.5),key=lambda c:tot[c]); M=[];
for s,e,*_ in iv[m]:
    if M and s<=M[-1][1]: M[-1][1]=max(M[-1][1],e)
    else: M.append([s,e])
gaps=[(a[1],b[0]) for a,b in zip(M,M[1:]) if b[0]-a[1]>50]
fr=[]
for s,e,q,_ in iv[ray]:
    if e-s<300: continue
    if fr and s-fr[-1][0]<12000: fr[-1][1]=max(fr[-1][1],e); fr[-1][3].append((s,e))
    else: fr.append([s,e,q,[(s,e)]])
R=[]
for s,e,q,p in fr:
    g=sum(b-a for a,b in gaps if s-500<a<e+500); busy=sum(max(0,min(x[1],e)-max(x[0],s)) for x in M); R.append((g/1e3,(e-s)/1e3,busy/1e3,(p[-1][0]-s)/1e3,len(p)))
R=R[3:-3]; z=[r for r in R if r[0]<.05]
print('%d frames; stillness behind builds %.2f ms a frame; none at all in %d'%(len(R),S.mean(r[0] for r in R),len(z)))
for n,i in (('builds take',1),('main works beside them',2),('from first packet to last',3)): print('  %s: all %.2f, with stillness %.2f, without %.2f'%(n,S.mean(r[i] for r in R),S.mean(r[i] for r in R if r[0]>=.05),S.mean(r[i] for r in z) if z else 0))
print('  stillness: '+' '.join('%d%%:%.2f'%(q,sorted(r[0] for r in R)[int(len(R)*q/100)]) for q in (25,50,75,90,97)))
