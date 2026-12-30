"""Functions of the title that use given globals (rip-relative). usage: py -3.11 -I refs.py <rva hex> [...]"""
import sys,struct,bisect
import numpy as np
f='@WORK@/GTA6/PrivateBuildV6/cache/images/larp-image-b99f876b74d4a77f.dll'; d=np.fromfile(f,dtype=np.uint8); raw=d.tobytes()
pe=struct.unpack_from('<I',raw,60)[0]; ns=struct.unpack_from('<H',raw,pe+6)[0]; oh=struct.unpack_from('<H',raw,pe+20)[0]
sec=[struct.unpack_from('<IIIIIIIII',raw,pe+24+oh+40*i+8) for i in range(ns)]; off=lambda r: next(s[3]+r-s[1] for s in sec if s[1]<=r<s[1]+max(s[0],s[2]))
xr,xs=struct.unpack_from('<II',raw,pe+24+112+24); o=off(xr); st=sorted(struct.unpack_from('<I',raw,o+12*i)[0] for i in range(xs//12))
T=[int(a,16) for a in sys.argv[1:]]
for s in sec:
    if not s[8]&0x20000000: continue
    b=d[s[3]:s[3]+s[2]].astype(np.int64); n=len(b)-3; v=b[:n]|b[1:n+1]<<8|b[2:n+2]<<16|b[3:n+3]<<24; v=np.where(v>=1<<31,v-(1<<32),v); at=np.arange(n)+s[1]
    for t in T:
        for x in (0,1,4):
            for a in at[v+at+4+x==t]: print('%x: at %x (+%d) in %x'%(t,a,x,st[bisect.bisect_right(st,int(a))-1]))
