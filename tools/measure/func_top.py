"""Hottest functions of one prof_at_flight dump, with their hottest instructions, ms per frame. (12/23)
usage: [EXE=<exe that ran>] py -3.11 -I func_top.py <image.dll> <fps> <dump.txt> <rows> [title|ours]"""
import sys,collections,re
sys.argv,a=[sys.argv[0],sys.argv[1],'0'],sys.argv; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
from func_compare import T_,O_
fps,dump,rows,which=float(a[2]),a[3],int(a[4]),a[5] if len(a)>5 else 'title'; im=T_ if which=='title' else O_; key='larp-image-b99f876b74d4a77f.dll"' if which=='title' else 'larp-134-v6.exe"'
R=collections.Counter(); base=None; t0=t1=None
for l in open(dump,encoding='utf-8',errors='replace'):
    k=l[:40]
    if 'SampledProfile' in k:
        q=l.split(',',5)
        if q[1].strip().isdigit():
            t1=int(q[1]); t0=t0 or t1
            if 'larp-134-v6.exe (' in q[2]: R[int(q[4],16)]+=1
    elif base is None and 'I-DC' in k and key in l: base=int(re.search(r'\),\s*(0x[0-9a-f]+)',l)[1],16)
u=.25/((t1-t0)/1e6*fps); C=collections.Counter(); S=collections.defaultdict(collections.Counter)
for x,c in R.items():
    if 0<=x-base<im.size: n=im.name(x-base); C[n]+=c*u; S[n][x-base]+=c*u
print('%s %.1f ms/frame'%(which,sum(C.values())))
for n,c in C.most_common(rows): print('%6.2f  %-14s spots %4d  %s'%(c,n,len(S[n]),' '.join('%x:%.2f'%(x,v) for x,v in S[n].most_common(6))))
