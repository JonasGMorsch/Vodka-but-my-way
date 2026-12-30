"""12/27: which work behind the builds counts as reading structures (by its program's bindings), in the order lists ran. usage: rays_first.py <pack> <list.txt>"""
import re,sys; import regs,why_split
f,rows=regs.rows(sys.argv[1]); raw=open(sys.argv[1],'rb'); N={l.split()[0]:l.split(None,2)[2].strip() for l in open('../shader-names.txt') if len(l.split())>2}
def st(h,k):
    e=rows.get((h,k,0)) or rows.get((h,k,1))
    if not e: return None
    raw.seek(e[0]); q=why_split.parse(raw.read(e[2])); return [(t,s,x,p) for t,s,x,p in q['rs'] if 200<=t<252] or None
L=open(sys.argv[2],encoding='utf8',errors='replace').read().splitlines(); ran=L[0].split()[1:]; order={x.lstrip('c'):i for i,x in enumerate(ran)}; at=next(i for i,x in enumerate(ran) if x[0]=='c'); R=[]
for l in L[1:]:
    m=re.match(r'(\d+)\.(\d+) (\S) (\S+) (.*)',l)
    if m and m[1] in order: R.append((order[m[1]],int(m[2]),m[5]))
R.sort(key=lambda r:r[:2]); seen=0; k=0
for r in R:
    if r[0]<=at: continue
    k+=1
    for a,b in re.findall(r'\b(cs|ps|ms)=(\w{16})',r[2]):
        s=st(int(b,16),{'cs':3,'ps':2,'ms':4}[a])
        if s:
            seen+=1
            if seen<=14: print('list',r[0],'entry',r[1],'after',k,'things:',a,b,N.get(b,'?'),s,re.findall(r' S\S+',r[2])[:3],r[2].split(' ')[1:6])
