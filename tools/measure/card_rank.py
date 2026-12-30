"""12/29: the card's time by program over whole runs of the loop, dearest first, with registers from the driver's cache table if there is one.
usage: card_rank.py <n> <run folder>..."""
import re,sys,collections as C,os,json
sys.path.insert(0,'@WORK@/victory-cache/scripts')
try:
    import regs; NAMES=regs.NAMES
except Exception: NAMES={}
n=int(sys.argv[1]); S=C.Counter(); X=C.Counter(); F=0; W=G=0; per=[]
for r in sys.argv[2:]:
    f0=0;w0=0
    for l in open(r+'/victory.log',encoding='utf8',errors='replace'):
        if "card's time per frame over" not in l: continue
        m=re.search(r'worked ([\d.]+) ms of ([\d.]+)',l)
        if float(m[1])<15: continue
        f=float(re.search(r'over (\d+) frames',l)[1]); F+=f; W+=f*float(m[1]); G+=f*float(m[2]); f0+=f; w0+=f*float(m[1])
        for ms,x,k in re.findall(r'\| ([\d.]+) ms \(([\d.]+)x\) ([^|]+)',l): k=k.strip(); k=re.sub(r'tex\d+','t',k); S[k]+=f*float(ms); X[k]+=f*float(x)
    if f0: per.append('%.1f'%(w0/f0))
print('%d frames, worked %.2f of %.2f ms; by run: %s; %d kinds, listed %.2f ms'%(F,W/F,G/F,' '.join(per),len(S),sum(S.values())/F))
c=0
for k,v in S.most_common(n):
    c+=v; h=re.search(r'cs=([0-9a-f]{16})',k); print('%6.3f ms  %5.1fx  sum %5.2f  %s %s'%(v/F,X[k]/F,c/F,k[:70],' '.join(NAMES.get(h[1],['']))[:50] if h else ''))
