"""CPU ms per game frame by root (title threads / ours) and leaf function, from a `profile` action samples text.
usage: py -3.11 -I leaf_by_root.py <samples.txt> <proc.exe> <fps> [rows=45]"""
import sys,collections
path,proc,fps=sys.argv[1],sys.argv[2],float(sys.argv[3]); rows=int(sys.argv[4]) if len(sys.argv)>4 else 45
C=collections.defaultdict(collections.Counter); M=collections.defaultdict(collections.Counter); T=collections.defaultdict(collections.Counter); t0=t1=None
other=collections.Counter()
for l in open(path,encoding='utf-8',errors='replace'):
    if 'SampledProfile' not in l[:40]: continue
    p=[x.strip() for x in l.split(',',7)]
    if len(p)<8 or not p[1].isdigit(): continue
    t=int(p[1]); t0=t0 or t; t1=t
    if proc+' (' not in p[2]: other[p[2].split(' (')[0]]+=1; continue
    root='title' if 'title_start' in p[6] else 'ours' if 'thread_start' in p[6] else 'other:'+p[6].split('!')[0]
    leaf=p[7].rsplit(',',2)[0].strip() if p[7].count(',')>=2 else p[7]
    if '!0x' in leaf: leaf=leaf.split('!')[0]+'!?'
    C[root][leaf]+=1; M[root][leaf.split('!')[0]]+=1; T[root][p[3]]+=1
f=(t1-t0)/1e6*fps
tot=sum(sum(c.values()) for c in C.values())
print('%.1f s, %.0f frames; game %.1f ms/frame; all other processes %.1f ms/frame:'%((t1-t0)/1e6,f,tot/f,sum(other.values())/f),', '.join('%s %.1f'%(k,v/f) for k,v in other.most_common(6)))
for r,c in sorted(C.items(),key=lambda x:-sum(x[1].values())):
    print('\n== %s: %.1f ms/frame on %d threads; modules: %s'%(r,sum(c.values())/f,len(T[r]),', '.join('%s %.1f'%(k,v/f) for k,v in M[r].most_common(8))))
    for k,v in c.most_common(rows): print('%8.2f  %s'%(v/f,k[:120]))
