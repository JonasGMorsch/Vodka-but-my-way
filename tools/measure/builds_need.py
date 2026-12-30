"""12/27: from a written-down frame (listing with READS): who wrote last what each batch of the structures' builds reads, in front of it on the graphics queue. usage: builds_need.py <list.txt>"""
import re,sys,collections as C
L=open(sys.argv[1],encoding='utf8',errors='replace').read().splitlines(); ran=L[0].split()[1:]; order={x.lstrip('c'):i for i,x in enumerate(ran)}; at=next(i for i,x in enumerate(ran) if x[0]=='c'); NM={l.split()[0]:l.split(None,2)[2].strip() for l in open('../shader-names.txt') if len(l.split())>2}
rows=[]
for l in L[1:]:
    m=re.match(r'(\d+)\.(\d+) (\S) (\S+) (.*)',l)
    if m and m[1] in order: rows.append((order[m[1]],int(m[2]),m[5]))
rows.sort(key=lambda r:r[:2]); W=[]
for r in rows:
    if r[0]>=at: break
    who=re.search(r'cs=(\w+)|ps=(\w+)|ms=(\w+)',r[2]); who=(who[1] or who[2] or who[3]) if who else r[2].split(' ')[0]
    for m in re.finditer(r' [uU]\d+(?:\.\d+)?=(?:buffer )?0x([0-9a-f]+)\+0x([0-9a-f]+)',r[2]): W.append((int(m[1],16),int(m[1],16)+int(m[2],16),r[0],r[1],who))
    m=re.match(r'copy 0x([0-9a-f]+)\S* ?<- (.*)',r[2])
    if m: n=re.search(r'(\d+) bytes|\+0x([0-9a-f]+)',r[2]); W.append((int(m[1],16),int(m[1],16)+(int(n[1]) if n and n[1] else int(n[2],16) if n else 1),r[0],r[1],'copy'))
print('builds are list',at,'of',len(ran),';',len(W),'writes in front with an address')
for r in rows:
    if ' READS ' not in r[2]: continue
    rd=[(int(a,16),int(b,16)) for a,b in re.findall(r'([0-9a-f]+)\.\.([0-9a-f]+)',r[2].split(' READS ')[1])]; c=C.Counter(); last=C.Counter()
    for x,y in rd:
        h=[w for w in W if w[0]<y and x<w[1]]
        if h: w=max(h,key=lambda w:w[2:4]); c[w[4]+' '+NM.get(w[4],'')]+=1; last[w[2]]+=1
        else: c['nobody in this frame']+=1
    print('batch %d.%d: %d ranges'%(r[0],r[1],len(rd))); [print('   %4d %s'%(n,k[:90])) for k,n in c.most_common(8)]; print('    lists of the last writers:',sorted(last.items()))
