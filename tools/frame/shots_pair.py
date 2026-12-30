"""Screenshots of a turns flight, off against on. usage: shots_pair.py <live log> <out.png>"""
import os,glob,datetime as D,bisect,sys
from PIL import Image,ImageChops,ImageStat
W=[l.split() for l in open(sys.argv[1]) if l.strip()]; u=lambda s:sum(float(x)*y for x,y in zip(s.split(':'),(3600,60,1))); T=[u(a) for a,_ in W]; P=[]
for f in sorted(glob.glob('pics-live/*')):
    t=D.datetime.utcfromtimestamp(os.path.getmtime(f)); s=t.hour*3600+t.minute*60+t.second+t.microsecond/1e6; i=bisect.bisect_right(T,s-.6)-1
    if i>=0 and s-T[i]>.8: P.append((s,W[i][1],f,Image.open(f).convert('RGB')))
P=P[-22:]; print([p[1] for p in P]); same=[];oth=[]
d=lambda a,b:sum(ImageStat.Stat(ImageChops.difference(a[3].resize((1280,720)),b[3].resize((1280,720)))).mean)/3
for a,b,c in zip(P,P[1:],P[2:]):
    if a[1]!=b[1]: oth.append(d(a,b)); same.append(d(a,c))
print('to the next, switched: %s\nto the one after, same setting: %s'%(' '.join('%.2f'%x for x in oth),' '.join('%.2f'%x for x in same)))
k=len(P)-1
while P[k][1]==P[k-1][1]: k-=1
a,b=sorted((P[k-1],P[k]),key=lambda p:p[1]); w=1600; h=w*a[3].height//a[3].width; o=Image.new('RGB',(w,2*h)); o.paste(a[3].resize((w,h)),(0,0)); o.paste(b[3].resize((w,h)),(0,h)); o.save(sys.argv[2]); print(a[2],a[1],b[2],b[1],a[3].size)
ImageChops.difference(a[3],b[3]).point(lambda v:min(255,v*6)).resize((w,h)).save(sys.argv[2].replace('.png','-diff.png'))
