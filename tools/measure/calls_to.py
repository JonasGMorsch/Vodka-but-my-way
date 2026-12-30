"""Direct calls and jumps to a title function. usage: calls_to.py <image> <rva>"""
import sys,struct,bisect
import numpy as np
f=open(sys.argv[1],'rb').read(); T=int(sys.argv[2],16); pe=struct.unpack_from('<I',f,60)[0]; ns=struct.unpack_from('<H',f,pe+6)[0]; oh=struct.unpack_from('<H',f,pe+20)[0]
S=[struct.unpack_from('<IIII',f,pe+24+oh+40*i+8)+(struct.unpack_from('<I',f,pe+24+oh+40*i+36)[0],) for i in range(ns)]; off=lambda r: next(ro+r-va for vs,va,rs,ro,_ in S if va<=r<va+max(vs,rs))
xr,xs=struct.unpack_from('<II',f,pe+24+112+24); o=off(xr); st=sorted(struct.unpack_from('<I',f,o+12*i)[0] for i in range(xs//12))
for vs,va,rs,ro,ch in S:
    if not ch&0x20000000: continue
    b=np.frombuffer(f,np.uint8,min(vs,rs),ro)
    for op in(0xe8,0xe9):
        i=np.nonzero(b[:-5]==op)[0]; d=(b[i+1].astype(np.int64)|b[i+2].astype(np.int64)<<8|b[i+3].astype(np.int64)<<16|b[i+4].astype(np.int64)<<24); d=np.where(d>=1<<31,d-(1<<32),d)
        for a in i[va+i+5+d==T]: print('%s at %x in %x'%('call' if op==0xe8 else 'jump',va+a,st[bisect.bisect_right(st,va+a)-1]))
