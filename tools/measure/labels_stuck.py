# 12/27: replays the queues from the renderer's record of waits and writes (labels-*.txt) and says which wait nobody answers. usage: labels_stuck.py <file>
import sys,re,collections as C
E=[]
for l in open(sys.argv[1]):
    m=re.match(r'(\d+) f(\d+) ([0-9a-f]+) (.+?) (0x[0-9a-f]+) (0x[0-9a-f]+) there (\S+) now (.*)',l)
    if m: E.append((int(m[1]),int(m[2]),int(m[3],16),m[4],int(m[5],16),int(m[6],16),m[8]))
print(len(E),'events over',round((E[-1][0])/1e6,1),'s', dict(C.Counter(e[3] for e in E)))
Q=C.defaultdict(list)
for k,e in enumerate(E):
    if e[3] in('run','waits','writes','ends'): Q[e[2]].append((k,e))
val=C.defaultdict(int); pos={q:0 for q in Q}; go=True
for e in E:
    if e[3]=='told': val[e[4]]=max(val[e[4]],e[5])
base={}
for q,v in Q.items():
    for k,e in v: 
        if e[3]=='waits' and e[4] not in base: base[e[4]]=1
W={e[4] for v in Q.values() for k,e in v if e[3] in('writes','ends')}
while go:
    go=False
    for q,v in Q.items():
        while pos[q]<len(v):
            k,e=v[pos[q]]
            if e[3] in('writes','ends'): val[e[4]]=max(val[e[4]],e[5])
            if e[3]=='waits' and val[e[4]]<e[5]: 
                n=re.search(r'Some\((\w+)\)',e[6]); 
                if e[4] in W or not n or int(n[1],16)<e[5]: break
            pos[q]+=1; go=True
for q,v in Q.items():
    if pos[q]<len(v):
        k,e=v[pos[q]]; print(f'queue {q}: stuck at {e[0]/1e3:.1f} ms, {len(v)-pos[q]} of {len(v)} left: {e[3]} {e[4]:#x} >= {e[5]:#x}, has {val[e[4]]:#x}, now {e[6]}')
        for t,f,c,w,a,x,n in [y for y in E if y[4]==e[4]][-14:]: print(f'     {t/1e3:10.1f} f{f} {c:x} {w} {x:#x}')
        if '-v' in sys.argv:
            for t,f,c,w,a,x,n in [y[1] for y in v[max(0,pos[q]-6):pos[q]+12]]: print(f'        | {t/1e3:10.1f} {w} {a:#x} {x:#x}')
    else: print(f'queue {q}: all {len(v)} done')
