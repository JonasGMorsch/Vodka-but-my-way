"""12/27: every instruction of the title that names a variable (rip-relative), with its function. usage: flag_xref.py <image.dll> <rva hex> [more]"""
import sys,struct,bisect,numpy as np
d=open(sys.argv[1],'rb').read(); pe=struct.unpack_from('<I',d,60)[0]; ns=struct.unpack_from('<H',d,pe+6)[0]; oh=struct.unpack_from('<H',d,pe+20)[0]
sec=[struct.unpack_from('<8sIIIIIIHHI',d,pe+24+oh+40*i) for i in range(ns)]; off=lambda r: next(q[4]+r-q[2] for q in sec if q[2]<=r<q[2]+max(q[1],q[3]))
xr,xs=struct.unpack_from('<II',d,pe+24+112+24); o=off(xr); fn=sorted(struct.unpack_from('<III',d,o+12*i) for i in range(xs//12)); st=[x[0] for x in fn]
want=[int(a,16) for a in sys.argv[2:]]
for q in sec:
    if not q[9]&0x20000000: continue
    b=np.frombuffer(d,np.uint8,q[3],q[4]).astype(np.int64); v=b[:-3]|b[1:-2]<<8|b[2:-1]<<16|b[3:]<<24; v=np.where(v>=1<<31,v-(1<<32),v); at=np.arange(len(v))+q[2]
    for w in want:
        for tail in (0,1,2,4):
            for i in np.where(at+4+tail+v==w)[0]:
                r=int(at[i]); k=bisect.bisect_right(st,r)-1; f=fn[k] if k>=0 and r<fn[k][1] else (0,0); p=int(i); raw=bytes(b[max(0,p-4):p+4+tail].astype(np.uint8))
                print('%x: at %x (+%d) in %x..%x  %s'%(w,r,tail,f[0],f[1],raw.hex(' ')))
