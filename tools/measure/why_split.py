"""12/27: neighbouring mesh draws of a written-down frame with the same programs: what is another for the second one, and whether the PIXEL program reads it.
usage: why_split.py <pack> <list.txt>"""
import sys,re,struct,collections as C; import regs
f,rows=regs.rows(sys.argv[1]); raw=open(sys.argv[1],'rb')
def bind(h,st):
    for k,e in rows.items():
        if k[0]==h and k[1]==st and k[2]==0: raw.seek(e[0]); return raw.read(e[1])
def parse(b):
    p=[4+4]                 # tag, stage
    u=lambda: (struct.unpack_from('<I',b,p[0])[0],p.__setitem__(0,p[0]+4))[0]
    def by(): n=u(); r=b[p[0]:p[0]+n]; p[0]+=n; return list(r)
    def ro(w): n=u(); r=[struct.unpack_from('<%dI'%w,b,p[0]+4*w*i) for i in range(n)]; p[0]+=4*w*n; return r
    by(); words=ro(4); ro(4); ro(10); roots=[by(),by(),by()]; ro(5); halves=ro(2); [u(),u(),u()]; reads=ro(4); slots=ro(2); cb=ro(3); rs=ro(4); sr=ro(4); u(); sa=ro(4); ua=ro(4)
    return dict(words=words,roots=roots,reads=reads,slots=slots,cb=cb,rs=rs,sr=sr,sa=sa,ua=ua,halves=halves)
if __name__=='__main__':
    L=[l for l in open(sys.argv[2],encoding='utf8',errors='replace') if ' mesh at ' in l and ' ps=' in l]
    P={}; W=C.Counter(); n=0; same=0; tabs=C.Counter(); prev=None; onlytable=0
    for l in L:
        ms,ps=re.search(r'ms=(\w+)',l)[1],re.search(r'ps=(\w+)',l)[1]
        if ps not in P: P[ps]=parse(bind(int(ps,16),2))
        q=P[ps]; l=l.split(' COUNTS ')[0]
        it=collections=C.defaultdict(list)
        for m in re.finditer(r' ([tubrnTU])(\d+)(?:\.(\d+))?=(.*?)(?= [tubrnTUS]\d+(?:\.\d+)?=| ARGS|$)',l): it[(m[1],int(m[2]),int(m[3] or 0))].append(m[4])
        want=[('b',s,e) for _,s,e in q['cb']]+[('r',s,e) for _,s,e,_ in q['rs']]+[('t',s,e) for _,s,e,_ in q['sr']]+[('u',s,e) for _,s,e,_ in q['ua']]+[('n',s,e) for s,e in q['slots']]+[('T',t,0) for t in q['roots'][1] if t<128]
        mine={k:it.get(k,['?'])[-1] for k in want}
        tables={s for _,s,src,_ in q['words'] if src==2}
        allv={k:v for k,v in it.items()}
        if prev and prev[0]==(ms,ps):
            n+=1; d=[k for k in mine if mine[k]!=prev[1].get(k)]
            ch={k[1] for k in set(allv)|set(prev[2]) if k[0]!='T' and allv.get(k)!=prev[2].get(k)}
            for k in d: W['%s%d.%d'%k]+=1
            if not d:
                same+=1
                hit=tables&ch
                if hit: onlytable+=1; tabs[tuple(sorted(hit))]+=1
        prev=((ms,ps),mine,allv)
    print(len(L),'draws with a pixel program,',n,'behind one of the same programs; nothing the pixel program names is another for',same,'; of these its table changes elsewhere for',onlytable,tabs.most_common(5))
    print('what the pixel program names and is another:',W.most_common(14))
    print('tables pixel programs take by a word, by draws:',C.Counter(tuple(sorted({s for _,s,src,_ in P[re.search(r"ps=(\w+)",l)[1]]['words'] if src==2})) for l in L).most_common(6))
    k=next(iter(P)); print(k,{a:b for a,b in P[k].items() if a in('words','reads','slots','cb','roots')})
