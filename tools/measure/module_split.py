"""CPU ms per frame of the game by module, from a prof_at_flight dump, and the hottest kernel/driver addresses by page. (12/24)
usage: py -3.11 -I module_split.py <fps> <dump.txt>"""
import sys,re,collections,bisect
fps,p=float(sys.argv[1]),sys.argv[2]; M=[]; R=collections.Counter(); t0=t1=None; th=collections.defaultdict(collections.Counter)
for l in open(p,encoding='utf-8',errors='replace'):
    k=l[:40]
    if 'SampledProfile' in k:
        q=l.split(',')
        if q[1].strip().isdigit():
            t1=int(q[1]); t0=t0 or t1
            if 'larp-134-v6.exe (' in q[2]: R[int(q[4],16)]+=1
    elif 'I-DC' in k or 'I-Start' in k:
        m=re.search(r'\),\s*(0x[0-9a-f]+),\s*(0x[0-9a-f]+)',l); n=re.findall(r'"([^"]+)"',l)
        if m and n and ('larp-134-v6' in l or '\\Windows\\' in l and ('.sys' in l.lower() or 'ntoskrnl' in l.lower())): M.append((int(m[1],16),int(m[2],16),n[-1].split('\\')[-1]))
M=sorted(set(M)); s=[m[0] for m in M]; u=.25/((t1-t0)/1e6*fps); C=collections.Counter(); A=collections.defaultdict(collections.Counter)
for a,c in R.items():
    i=bisect.bisect_right(s,a)-1; n=M[i][2] if i>=0 and a<M[i][1] else ('kernel?' if a>>63 else '?'); C[n]+=c*u
    if a>>63: A[n][(a-(M[i][0] if i>=0 else 0))>>8<<8]+=c*u
print('total %.1f'%sum(C.values())); [print('%7.2f  %s'%(c,n)) for n,c in C.most_common(22)]
