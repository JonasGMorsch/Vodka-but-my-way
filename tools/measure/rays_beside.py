"""12/27: from a written-down frame (listing with READS): what runs between the structures' builds and the first rays, and which of it touches memory the builds read or write. usage: rays_beside.py <list.txt>"""
import re,sys,collections as C
L=open(sys.argv[1],encoding='utf8',errors='replace').read().splitlines(); ran=L[0].split()[1:]; order={x.lstrip('c'):i for i,x in enumerate(ran)}; at=next(i for i,x in enumerate(ran) if x[0]=='c')
rows=[]
for l in L[1:]:
    m=re.match(r'(\d+)\.(\d+) (\S) (\S+) (.*)',l)
    if m and m[1] in order: rows.append((order[m[1]],int(m[2]),m[3],m[5],m[1]))
rows.sort(key=lambda r:r[:2]); rd=[];wr=[]
for r in rows:
    if ' READS ' in r[3]:
        rd+=[(int(a,16),int(b,16)) for a,b in re.findall(r'([0-9a-f]+)\.\.([0-9a-f]+)',r[3].split(' READS ')[1])]
        wr+=[int(x,16) for x in re.findall(r'0x([0-9a-f]+) (?:again )?of',r[3])]
first=next(r for r in rows if r[0]>at and re.search(r' S\d+\.\d+=0x[1-9a-f]',r[3])); print('builds are list',at,'of',len(ran),'; first rays: list',first[0],'entry',first[1],first[3][:60],'; in lists',first[4])
mid=[r for r in rows if at<r[0] and r[:2]<first[:2]]; print(len(mid),'things between, in lists',C.Counter(r[0] for r in mid)); inlist=[r for r in mid if r[0]==first[0]]
print(len(inlist),'of them in the list of the first rays:',C.Counter(re.split(r'[ =]',r[3])[0] for r in inlist).most_common())
def hits(rs,what):
    out=C.Counter()
    for r in rs:
        for m in re.finditer(r' ([utnrbTU]\d+(?:\.\d+)?)=(?:buffer )?0x([0-9a-f]+)(?:\+0x([0-9a-f]+))?',r[3]):
            a=int(m[2],16); b=a+int(m[3] or '1',16)
            if m[1][0] in 'uU':
                n=sum(x<b and a<y for x,y in rd)
                if n: out[('writes what builds read',r[0],re.search(r'cs=\w+|ps=\w+|ms=\w+|copy',r[3])[0],m[1],hex(a),hex(b-a),n)]+=1
            if any(a<=w<b for w in wr): out[('names a structure being built',r[0],re.search(r'cs=\w+|ps=\w+|ms=\w+|copy',r[3])[0],m[1],hex(a))]+=1
    print(what,len(out)); [print('  ',n,k) for k,n in out.most_common(14)]
hits(mid,'between builds and first rays:'); hits(inlist,'newly beside the builds with the split:')
print('copies between:',[r[3][:150] for r in inlist if r[3].startswith('copy')][:12])
