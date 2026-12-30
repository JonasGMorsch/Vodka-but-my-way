"""12/29: a copy of a pack with programs added that it does not have (a small pack's rows). The old file is only read. Every old program is checked to be byte for byte what it was.
usage: add_programs.py <base.pack> <small.pack> <out.pack> [--dry]"""
import struct,sys,os,mmap
base,small,out=sys.argv[1:4]; dry='--dry' in sys.argv
def table(p):
    f=open(p,'rb'); m=mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ); assert m[:8]==b'HUSTLER2'; n=struct.unpack_from('<I',m,8)[0]; return m,[bytes(m[16+56*i:72+56*i]) for i in range(n)]
key=lambda r:(struct.unpack_from('<Q',r)[0],r[8],r[9]); at=lambda r:struct.unpack_from('<Q',r,16)[0]; size=lambda r:struct.unpack_from('<I',r,12)[0]+struct.unpack_from('<I',r,48)[0]
A,a=table(base); B,b=table(small); have={key(r) for r in a}; new=[r for r in b if key(r) not in have]
print(len(a),'programs,',len(b),'offered,',len(new),'new;',len(b)-len(new),'there already; base sorted by key:',[key(r) for r in a]==sorted(key(r) for r in a))
rows=sorted([(key(r),r,A) for r in a]+[(key(r),r,B) for r in new],key=lambda x:x[0]); assert len({k for k,_,_ in rows})==len(rows)
if dry: sys.exit()
assert not os.path.exists(out),'exists'; tmp=out+'.partial'; pos=16+56*len(rows); place=[]
with open(tmp,'wb',buffering=8<<20) as h:
    for k,r,M in rows: pos=(pos+15)&~15; place.append(pos); pos+=size(r)
    h.write(b'HUSTLER2'+struct.pack('<I',len(rows))+b'\0'*4)
    for (k,r,M),p in zip(rows,place): q=bytearray(r); struct.pack_into('<Q',q,16,p); h.write(q)
    w=16+56*len(rows)
    for (k,r,M),p in zip(rows,place): h.write(b'\0'*(p-w)); h.write(M[at(r):at(r)+size(r)]); w=p+size(r)
O,o=table(tmp); assert len(o)==len(rows); old={key(r):(r,A) for r in a}|{key(r):(r,B) for r in new}
for r in o:
    s,M=old[key(r)]; assert r[:16]+r[24:]==s[:16]+s[24:] and O[at(r):at(r)+size(r)]==M[at(s):at(s)+size(s)],key(r)
O.close(); os.rename(tmp,out)
p=out[:-5]+'.pipelines'
if not os.path.exists(p): os.link(base[:-5]+'.pipelines',p)
print('written and checked:',out,os.path.getsize(out)>>20,'MiB')
