"""Reads bytes of the title image by rva (12/23). usage: rd.py <rva hex> <count of u32> [...pairs]"""
import struct,sys
f=open(r'@WORK@\GTA6\PrivateBuildV6\cache\images\larp-image-b99f876b74d4a77f.dll','rb'); d=f.read(4096); pe=struct.unpack_from('<I',d,60)[0]; ns=struct.unpack_from('<H',d,pe+6)[0]; so=struct.unpack_from('<H',d,pe+20)[0]
sec=[struct.unpack_from('<8sIIII',d,pe+24+so+40*i) for i in range(ns)]
for a,n in zip(sys.argv[1::2],sys.argv[2::2]):
    r=int(a,16); n=int(n); s=next(s for s in sec if s[2]<=r<s[2]+max(s[1],s[3])); f.seek(r-s[2]+s[4]); print(a,s[0].decode().strip('\0'),' '.join('%x'%x for x in struct.unpack('<%dI'%n,f.read(4*n))))
