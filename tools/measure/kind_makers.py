"""12/29: where the title writes a small number into [reg+0xc] (the kind of an entry of the save queue), near its save code. usage: kind_makers.py <from rva> <to rva> <number hex> [...]"""
import sys,re,struct
IMG='@WORK@/GTA6/PrivateBuildV6/cache/images/larp-image-b99f876b74d4a77f.dll'; I=open(IMG,'rb').read(); pe=struct.unpack_from('<I',I,60)[0]; n=struct.unpack_from('<H',I,pe+6)[0]; o=pe+24+struct.unpack_from('<H',I,pe+20)[0]
S=[struct.unpack_from('<IIII',I,o+40*i+8) for i in range(n)]; off=lambda r: next(ro+r-va for vs,va,rs,ro in S if va<=r<va+max(vs,rs)); a,b=int(sys.argv[1],16),int(sys.argv[2],16); t=I[off(a):off(a)+b-a]
for k in sys.argv[3:]:
    v=struct.pack('<I',int(k,16))
    for pat,what in ((rb'[\x40-\x4f]?\xc7[\x40-\x47]\x0c'+re.escape(v),'mov [r+0c]'),(rb'\xb9'+re.escape(v)+rb'(?=.{0,24}\xe8)','ecx = then call'),(rb'\x83[\x78-\x7f]\x0c'+v[:1],'cmp [r+0c]')):
        for m in re.finditer(pat,t,re.S): print(k,what,'%x'%(a+m.start()))
