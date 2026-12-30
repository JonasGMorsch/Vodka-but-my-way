"""12/27: a written-down frame (LARP_PC_RENDER_SHEET ...-list.txt) in the order the card runs it: each list with its kinds of calls, and where ray structures are built and read. usage: frame_order.py <list.txt>"""
import sys,re,collections as C
L=open(sys.argv[1],encoding='utf8',errors='replace').read().splitlines(); ran=[int(x) for x in L[0].split()[1:] if x.isdigit()]; by=C.defaultdict(list)
for l in L[1:]:
    m=re.match(r'(\d+)\.(\d+) (.*)',l)
    if m: by[int(m[1])].append((int(m[2]),m[3]))
for i,n in enumerate(ran):
    c=sorted(by.get(n,[])); k=C.Counter(x[1].split()[0] for x in c); b=[a for a,t in c if 'structures 0x' in t]; tr=[a for a,t in c if re.search(r'accel|tlas|rays |trace|structure',t,re.I) and a not in b]
    print('%3d list %d: %4d calls %s%s%s'%(i,n,len(c),dict(k),'  BUILDS at %s'%b if b else '','  TRACES %s'%tr[:6] if tr else ''))
