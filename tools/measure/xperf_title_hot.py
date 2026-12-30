"""Hottest places in the title's own code, from the SampledProfile lines of a dump (12/23).
usage: py -3.11 -I xperf_title_hot.py <samples.txt> <image dll> <game frames in the trace>"""
import sys,collections
path,img,fr=sys.argv[1],sys.argv[2],float(sys.argv[3]); a=collections.Counter(); T=collections.defaultdict(collections.Counter); n=0
for l in open(path,encoding='utf-8',errors='replace'):
    p=[x.strip() for x in l.split(',')]
    if not any(img in x for x in p[5:]): continue
    leaf=next((x for x in p[5:] if '!' in x),'')
    if not img in p[-2]+p[-3] and not leaf.startswith(img): continue
    x=int(p[4],16); a[x]+=1; n+=1; T[x>>6][p[3]]+=1
print('samples in title code %d = %.1f ms/frame, addresses %d'%(n,n/fr,len(a)))
b=collections.Counter()
for x,c in a.items(): b[x>>6]+=c
tot=0
for k,(x,c) in enumerate(b.most_common(40)):
    tot+=c; top=sorted(((v,y) for y,v in a.items() if y>>6==x),reverse=True)[:3]
    print('%2d %5.2f ms/frame %4.1f%% cum %4.1f%%  0x%x  threads %d  top %s'%(k+1,c/fr,100*c/n,100*tot/n,x<<6,len(T[x]),' '.join('%x:%d'%(y,v) for v,y in top)))
