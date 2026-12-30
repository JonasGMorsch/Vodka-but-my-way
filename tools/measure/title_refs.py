"""Who in the title touches an address: rip-relative operands into [rva, rva+len) (12/26). usage: title_refs.py <image> <rva>[:len] ..."""
import sys,struct,numpy as np
I=open(sys.argv[1],'rb').read(); pe=struct.unpack_from('<I',I,60)[0]; n=struct.unpack_from('<H',I,pe+6)[0]; o=pe+24+struct.unpack_from('<H',I,pe+20)[0]
S=[(I[o+40*i:o+40*i+8].rstrip(b'\0').decode('latin1'),)+struct.unpack_from('<IIII',I,o+40*i+8)+struct.unpack_from('<I',I,o+40*i+36) for i in range(n)]
if '-s' in sys.argv: [print('%-9s rva %x size %x raw %x at %x'%s[:5]) for s in S]
# functions from .pdata
pd=next((s for s in S if s[0]=='.pdata'),None); P=None
if pd is not None: P=np.frombuffer(I[pd[4]:pd[4]+pd[3]//12*12],'<u4').reshape(-1,3); P=P[P[:,0]>0]
def fn(r):
    if P is None: return 0
    i=int(np.searchsorted(P[:,0],r,'right'))-1; return int(P[i,0]) if i>=0 and P[i,0]<=r<P[i,1] else 0
for a in sys.argv[2:]:
    if a.startswith('-'): continue
    lo,_,ln=a.partition(':'); lo=int(lo,16); hi=lo+int(ln or '8',16); print('== %x-%x'%(lo,hi))
    for name,vs,va,rs,ra,fl in S:
        if not fl&0x20000000 or not rs: continue
        b=np.frombuffer(I,'u1',rs,ra)
        for sh in range(4):
            d=np.frombuffer(I,'<i4',(rs-sh)//4,ra+sh).astype(np.int64); at=va+sh+4*np.arange(len(d),dtype=np.int64)
            for ex in (0,1,4):
                for i in np.nonzero((d+at+4+ex>=lo)&(d+at+4+ex<hi))[0]:
                    p=int(at[i]); q=p-va+ra; pre=I[q-3:q]
                    if (pre[2]&0xC7)!=5: continue
                    print('  %x in fn %x -> %x  bytes %s'%(p-3,fn(p),int(d[i])+p+4+ex,I[q-4:q+4+ex].hex()))
