"""12/26: a copy of a pack in which only the listed compute programs are another pack's; every other byte stays. splice_pack.py <base.pack> <from.pack> <choice file> <out.pack>"""
import sys,os,shutil,struct
base,src,ch,out=sys.argv[1:5]; W={(int(l.split()[0],16),int(l.split()[1])) for l in open(ch) if l.strip() and l[0]!='#'}
def table(p):
    f=open(p,'rb'); assert f.read(8)==b'HUSTLER2'; n=struct.unpack('<I',f.read(4))[0]; f.seek(16); return f,[bytearray(f.read(56)) for _ in range(n)]
key=lambda r:(struct.unpack_from('<Q',r,0)[0],r[8]); at=lambda r:struct.unpack_from('<Q',r,16)[0]; size=lambda r:struct.unpack_from('<I',r,12)[0]+struct.unpack_from('<I',r,48)[0]
assert not os.path.exists(out),'exists'; f,A=table(base); g,B=table(src); shutil.copyfile(base,out); h=open(out,'r+b'); h.seek(0,2); end=h.tell(); done=set()
for i,(a,b) in enumerate(zip(A,B)):
    assert key(a)==key(b)
    if key(a) not in W: continue
    f.seek(at(a)); g.seek(at(b)); x,y=f.read(size(a)),g.read(size(b)); done.add(key(a))
    other=[k for k in range(56) if a[k]!=b[k] and not(12<=k<24 or 48<=k<52)]
    if x==y and not other: print('%016x same'%key(a)[0]); continue
    pad=-end%16; h.seek(end); h.write(b'\0'*pad+y); r=bytearray(b); struct.pack_into('<Q',r,16,end+pad); h.seek(16+56*i); h.write(r); end+=pad+len(y); print('%016x %d -> %d bytes, other fields %s'%(key(a)[0],size(a),size(b),other))
assert done==W,W-done; os.path.exists(out[:-5]+'.pipelines') or os.link(base[:-5]+'.pipelines',out[:-5]+'.pipelines'); print(len(done),'spliced')
