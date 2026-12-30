"""Who calls (or jumps to, or takes the address of) a title function (12/26). usage: title_calls.py <rva> ..."""
import sys,struct,numpy as np
I=open('@WORK@/GTA6/PrivateBuildV6/cache/images/larp-image-b99f876b74d4a77f.dll','rb').read(); pe=struct.unpack_from('<I',I,60)[0]; n=struct.unpack_from('<H',I,pe+6)[0]; o=pe+24+struct.unpack_from('<H',I,pe+20)[0]
S=[(I[o+40*i:o+40*i+8].rstrip(b'\0'),)+struct.unpack_from('<IIII',I,o+40*i+8) for i in range(n)]
_,vs,va,rs,ra=S[0]; pd=next(s for s in S if s[0]==b'.pdata'); P=np.frombuffer(I[pd[4]:pd[4]+pd[3]//12*12],'<u4').reshape(-1,3); P=P[P[:,0]>0]
def fn(r):
    i=int(np.searchsorted(P[:,0],r,'right'))-1; return int(P[i,0]) if i>=0 and P[i,0]<=r<P[i,1] else 0
D=[(va+sh+4*np.arange((rs-sh)//4,dtype=np.int64),np.frombuffer(I,'<i4',(rs-sh)//4,ra+sh).astype(np.int64)) for sh in range(4)]
for a in sys.argv[1:]:
    t=int(a,16); print('== %x'%t)
    for at,d in D:
        for i in np.nonzero(d+at+4==t)[0]:
            p=int(at[i]); q=p-va+ra; b=I[q-1]; k={0xe8:'call',0xe9:'jmp'}.get(b) or ('lea' if I[q-2]==0x8d and b&0xC7==5 else None) or ('jcc' if I[q-2]==0x0f and b&0xf0==0x80 else None)
            if k: print('  %-4s at %x in fn %x'%(k,p-1,fn(p)))
