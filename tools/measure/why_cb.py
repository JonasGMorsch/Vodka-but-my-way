"""12/27: for the pixel programs of a written-down frame: what would have to go into a joined draw's row for them, by draws. usage: why_cb.py <pack> <list.txt>"""
import sys,re,collections as C; import regs,why_split
why_split.f,why_split.rows=regs.rows(sys.argv[1]); 
def bind(h,st):
    e=why_split.rows.get((h,st,0)); why_split.raw.seek(e[0]); return why_split.raw.read(e[2])
why_split.raw=open(sys.argv[1],'rb'); why_split.bind=bind
L=[l for l in open(sys.argv[2],encoding='utf8',errors='replace') if ' mesh at ' in l and ' ps=' in l]
P={}; S=C.Counter(); reads=C.Counter(); n=C.Counter(); prev=None; J=0
for l in L:
    ms,ps=re.search(r'ms=(\w+)',l)[1],re.search(r'ps=(\w+)',l)[1]; n[ps]+=1
    if ps not in P: P[ps]=why_split.parse(bind(int(ps,16),2))
    q=P[ps]; l=l.split(' COUNTS ')[0]; it={}
    for m in re.finditer(r' ([tubrnTU])(\d+)(?:\.(\d+))?=(.*?)(?= [tubrnTUS]\d+(?:\.\d+)?=| ARGS|$)',l): it[(m[1],int(m[2]),int(m[3] or 0))]=m[4]
    if prev and prev[0]==(ms,ps):
        k=[('b',s,e) for _,s,e in q['cb']]+[('r',s,e) for _,s,e,_ in q['rs']]+[('t',s,e) for _,s,e,_ in q['sr']]
        d=tuple(sorted('%s%d.%d'%x for x in k if it.get(x)!=prev[1].get(x))); S[d]+=1
        if d:
            for x in d:
                if x[0]=='b':
                    s,e=map(int,x[1:].split('.')); reads[x,max([w[1]*4+w[2] for w in [(0,0,0)]] )]+=0
    prev=((ms,ps),it)
print(S.most_common(12)); print(len(n),'pixel programs; by draws',n.most_common(12))
