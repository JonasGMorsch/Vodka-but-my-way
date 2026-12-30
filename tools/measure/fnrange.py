import struct,sys,bisect
f=open(sys.argv[1],'rb'); d=f.read(4096); pe=struct.unpack_from('<I',d,60)[0]; ns=struct.unpack_from('<H',d,pe+6)[0]; so=struct.unpack_from('<H',d,pe+20)[0]
pr,ps=struct.unpack_from('<II',d,pe+24+112+24); sec=[struct.unpack_from('<8sIIII',d,pe+24+so+40*i) for i in range(ns)]
o=next(pr-s[2]+s[4] for s in sec if s[2]<=pr<s[2]+max(s[1],s[3])); f.seek(o); t=f.read(ps); R=sorted(struct.unpack_from('<II',t,i) for i in range(0,ps-11,12))
for a in sys.argv[2:]:
    r=int(a,16); i=bisect.bisect_right(R,(r,1<<40))-1; g=R[i]
    if not g[0]<=r<g[1]: g=(max(g[1],r-0x40),min(R[i+1][0],r+0x200))   # a leaf: no entry of its own
    sys.stdout.write('%s 0x%x 0x%x\n'%(a,0x140000000+g[0],0x140000000+g[1]))
