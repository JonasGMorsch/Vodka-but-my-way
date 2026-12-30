"""Disassembles the title around addresses, on instruction borders of the function they are in, with loops marked (12/23).
usage: py -3.11 -I dis_title.py <image.dll> <before> <after> <rva hex> [...]"""
import sys,struct,bisect,subprocess,re
f,be,af=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]); d=open(f,'rb').read()
pe=struct.unpack_from('<I',d,60)[0]; ns=struct.unpack_from('<H',d,pe+6)[0]; oh=struct.unpack_from('<H',d,pe+20)[0]
sec=[struct.unpack_from('<IIII',d,pe+24+oh+40*i+8) for i in range(ns)]; off=lambda r: next(ro+r-va for vs,va,rs,ro in sec if va<=r<va+max(vs,rs))
xr,xs=struct.unpack_from('<II',d,pe+24+112+24); o=off(xr); fn=sorted(struct.unpack_from('<III',d,o+12*i) for i in range(xs//12)); st=[x[0] for x in fn]
for a in sys.argv[4:]:
    r=int(a,16); i=bisect.bisect_right(st,r)-1; b,e,_=fn[i]
    if r>=e:              # a function without unwind data: starts after the padding before it
        b=r
        while d[off(b)-1]!=0xCC or d[off(b)-2]!=0xCC: b-=1
        e=r+af
    t=subprocess.run([r'C:\Program Files\LLVM\bin\llvm-objdump.exe','-d','--no-show-raw-insn','-M','intel','--start-address=%#x'%(0x140000000+b),'--stop-address=%#x'%(0x140000000+min(e,r+af)),f],capture_output=True,text=True).stdout
    L=[(int(m[1],16)-0x140000000,m[2]) for m in re.finditer(r'^\s*([0-9a-f]+):\s+(.*)$',t,re.M)]
    print('=== %x in %x-%x'%(r,b,e)); k=max((n for n,(x,_) in enumerate(L) if x<=r),default=0)
    for n,(x,s) in enumerate(L):
        if k-be<=n<=k+af//4: print('%s %x: %s'%('>>' if x==r else '  ',x,re.sub(r'\s*<.*?>','',s.replace('\t',' ')).replace('0x14','')))
