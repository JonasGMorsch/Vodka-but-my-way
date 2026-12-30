"""The card's time by program, the older path (tac) beside direct drawing (ddc), over a whole lap (12/26). usage: card_compare.py <run of tac> <run of ddc> [rows=45]
Weighted by frames; only reports in which the card worked over 20 ms a frame count (the drive; loading screens spoiled the first version's averages). The older path names its forty heaviest only: '-' = never among them."""
import re,sys,collections as C
B='@WORK@/GTA6/PrivateBuildV6/benchmarks/'
rows=int(sys.argv[3]) if len(sys.argv)>3 else 45
idle=[0,0]
def old(run):
    S=C.Counter(); n=0; cl=C.Counter(); cn=0; rep=0; tot=0
    for l in open(B+run+'/victory.log',encoding='utf8',errors='replace'):
        if 'time by what ran' in l:
            if float(re.search(r'graphics queue ([\d.]+) ms',l)[1])<20: continue
            f=float(re.search(r'over (\d+) frames',l)[1]); n+=f; tot+=f*float(re.search(r'graphics queue ([\d.]+) ms',l)[1])
            m=re.search(r'ms\): between lists ([\d.]+)|; between lists ([\d.]+) \(',l); idle[0]+=f*float(m[1] or m[2]) if m else 0
            for name,ms in re.findall(r'(?:; |in ms\): )([^;]*?) ([\d.]+) \([\d.]+, [\d.]+\)',l): S[name.replace('compute ','cs=')]+=f*float(ms)
            for k in cur: cl[k]+=f*cur[k]
        elif 'time by class' in l: cur={a:float(b) for a,b in re.findall(r'(\w+) ([\d.]+) ms in',l)}
    idle[0]/=n; return {k:v/n for k,v in S.items()},{k:v/n for k,v in cl.items()},tot/n
def new(run):
    S=C.Counter(); X=C.Counter(); n=0; rep=0; tot=0
    for l in open(B+run+'/victory.log',encoding='utf8',errors='replace'):
        if "card's time per frame over" not in l: continue
        w=re.search(r'worked ([\d.]+) ms of ([\d.]+)',l)
        if float(w[1])<20: continue
        f=float(re.search(r'over (\d+) frames',l)[1]); n+=f; tot+=f*float(w[1]); idle[1]+=f*(float(w[2])-float(w[1]))
        S['(kinds not named)']+=f*float(re.search(r'in \d+ lists, ([\d.]+) ms',l)[1])
        for ms,x,name in re.findall(r'\| ([\d.]+) ms \(([\d.]+)x\) ([^|]*?)(?= \||$)',l.rstrip()):
            name=name.strip(); 
            if name.startswith('draws'): name='draws'
            S[name]+=f*float(ms); X[name]+=f*float(x)
    idle[1]/=n; return {k:v/n for k,v in S.items()},{k:v/n for k,v in X.items()},tot/n
o,oc,ot=old(sys.argv[1]); d,x,dt=new(sys.argv[2])
print(f'card working, ms a frame: older {ot:.2f}, direct {dt:.2f}')
print(f'card without work between lists, ms a frame: older {idle[0]:.2f}, direct {idle[1]:.2f}')
print('older by class:',{k:round(v,2) for k,v in oc.items()}); print('direct: programs',round(sum(v for k,v in d.items() if k.startswith('cs=')),2),'draws',round(d.get('draws',0),2),'rest',{k:round(v,2) for k,v in d.items() if not k.startswith('cs=') and k!='draws'})
print('\nprogram                  older  direct  times'); 
for k in sorted(set(o)|set(d),key=lambda k:-max(o.get(k,0),d.get(k,0)))[:rows]:
    if k.startswith('between') or k=='draws': continue
    print(f"{k[:58]:58} {o[k] if k in o else -1:6.3f} {d[k] if k in d else -1:6.3f}  {x.get(k,0):.1f}".replace('-1.000','     -'))
