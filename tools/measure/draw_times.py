"""12/27: what each draw of a written-down frame costs with the card to itself (listing with TICKS, 10 ns each): by whether it is seen, by passes, by pixel programs.
usage: draw_times.py <list.txt> [least targets=5] [programs=14]"""
import re,sys,collections as C,numpy as np
least=int(sys.argv[2]) if len(sys.argv)>2 else 5; D=[]
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    q=re.search(r'COUNTS vertices (\d+) groups (\d+) triangles (\d+) clipped (\d+) pixels (\d+) TICKS (\d+)',l); m=re.search(r' TO \[([^\]]*)\]',l)
    if not q or not m: continue
    v=list(map(int,q.groups())); g=lambda k:(re.search(r'\b%s=(\w+)'%k,l) or [0,'-'])[1]
    D.append((m[1].count(':Target'),':Depth' in m[1],v[1],v[2],v[3],v[4],v[5]/100,g('ms') if g('ms')!='-' else 'vs '+g('vs'),g('ps')))
base=np.median([d[6] for d in D if d[2]==0 and d[3]==0]) if any(d[2]==0 and d[3]==0 for d in D) else 0
print(len(D),'draws; an empty one with the card to itself: %.2f us (that is taken off below)'%base)
def cls(d): return 'empty' if not d[2] and not d[3] else 'hidden' if not d[5] else 'under 1 px a triangle' if d[5]<d[4] else '1 to 4 px' if d[5]<4*d[4] else 'over 4 px'
for name,sel in (('passes with %d targets and more'%least,lambda d:d[0]>=least),('fewer targets',lambda d:0<d[0]<least),('only depth',lambda d:d[0]==0)):
    S=[d for d in D if sel(d)]; T=C.OrderedDict((k,[0,0,0,0,0.]) for k in('empty','hidden','under 1 px a triangle','1 to 4 px','over 4 px'))
    for d in S:
        x=T[cls(d)]; x[0]+=1;x[1]+=d[2];x[2]+=d[3];x[3]+=d[5];x[4]+=max(0,d[6]-base)
    tot=sum(x[4] for x in T.values()); print('\n%s: %d draws, %.2f ms one behind the other'%(name,len(S),tot/1e3))
    for k,x in T.items(): print('   %-22s %5d draws %8d threads %8d triangles %8d pixels %6.2f ms  %5.1f%%  %6.2f ns a triangle'%(k,*x[:4],x[4]/1e3,100*x[4]/max(tot,1e-9),1e3*x[4]/max(x[2],1)))
P=C.defaultdict(lambda:[0,0,0,0.])
for d in D:
    if d[0]>=least: x=P[d[8]]; x[0]+=1;x[1]+=d[3];x[2]+=d[5];x[3]+=max(0,d[6]-base)
print()
for k,x in sorted(P.items(),key=lambda x:-x[1][3])[:int(sys.argv[3]) if len(sys.argv)>3 else 14]: print('   ps %s %5d draws %8d triangles %8d pixels %6.3f ms %7.2f ns a pixel'%(k,*x[:3],x[3]/1e3,1e3*x[3]/max(x[2],1)))
