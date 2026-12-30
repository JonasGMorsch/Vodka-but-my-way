import struct,mmap
F='@GAME@/game_scarlett_master.exe'
b=open(F,'rb').read()
pe=struct.unpack_from('<I',b,0x3c)[0]; n=struct.unpack_from('<H',b,pe+6)[0]; o=pe+24+struct.unpack_from('<H',b,pe+20)[0]
S=[(b[o+40*i:o+40*i+8].rstrip(b'\0').decode(),)+struct.unpack_from('<IIII',b,o+40*i+8) for i in range(n)]
BASE=struct.unpack_from('<Q',b,pe+24+24)[0]
def off(r):
    for nm,vs,va,rs,ro in S:
        if va<=r<va+rs: return ro+r-va
def rva(f):
    for nm,vs,va,rs,ro in S:
        if ro<=f<ro+rs: return va+f-ro
def imports():
    d=struct.unpack_from('<II',b,pe+24+112+8)[0]; out={}; p=off(d)
    while True:
        ilt,_,_,nm,iat=struct.unpack_from('<IIIII',b,p)
        if not nm: break
        lib=b[off(nm):b.index(b'\0',off(nm))].decode(); k=0; t=ilt or iat
        while True:
            v=struct.unpack_from('<Q',b,off(t)+8*k)[0]
            if not v: break
            name=('#%d'%(v&0xffff)) if v>>63 else b[off(v)+2:b.index(b'\0',off(v)+2)].decode()
            out[iat+8*k]=(lib,name); k+=1
        p+=20
    return out
