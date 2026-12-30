"""The title's data as its file has it: tpeek.py <rva> [count] ... as hex, int and float (12/26)"""
import sys,struct
I=open('@WORK@/GTA6/PrivateBuildV6/cache/images/larp-image-b99f876b74d4a77f.dll','rb').read(); pe=struct.unpack_from('<I',I,60)[0]; n=struct.unpack_from('<H',I,pe+6)[0]; o=pe+24+struct.unpack_from('<H',I,pe+20)[0]
S=[struct.unpack_from('<IIII',I,o+40*i+8) for i in range(n)]
for a in sys.argv[1:]:
    r,_,c=a.partition(':'); r=int(r,16)
    for k in range(int(c or 1)):
        x=r+4*k; s=next((s for s in S if s[1]<=x<s[1]+max(s[0],s[2])),None)
        if not s or x-s[1]>=s[2]: print('%x: not in the file (zero at start)'%x); continue
        v=I[x-s[1]+s[3]:x-s[1]+s[3]+4]; print('%x: %08x  %d  %.4g'%(x,struct.unpack('<I',v)[0],struct.unpack('<i',v)[0],struct.unpack('<f',v)[0]))
