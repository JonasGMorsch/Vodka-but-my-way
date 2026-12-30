"""12/27: what a value of a program (dxc -dumpbin text) is made of. usage: back.py <file.ll> <%value> [depth]"""
import re,sys
D={}
for n,l in enumerate(open(sys.argv[1],errors='replace'),1):
    m=re.match(r'\s+(%[\w.]+) = (.*?)(?:\s+; .*)?$',l.rstrip('\n'))
    if m: D[m[1]]=(n,m[2])
seen=set(); out=[]
def go(x,d):
    if x in seen or x not in D or d<0: return
    seen.add(x); n,b=D[x]; out.append((n,x,b))
    for y in re.findall(r'%[\w.]+',re.sub(r'%dx\.types\.\S+','',b)): go(y,d-1)
go(sys.argv[2],int(sys.argv[3]) if len(sys.argv)>3 else 12)
for n,x,b in sorted(out): print(n,x,'=',re.sub(r'call (\S+) @dx\.op\.',r'\1 ',b)[:170])
