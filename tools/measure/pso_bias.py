"""pso_bias.py [file.pipelines]: of every pipeline the game creates, the depth format as the engine passed it and its depth offsets. 12/28."""
import struct,collections,sys
d=open(sys.argv[1] if len(sys.argv)>1 else '@WORK@/GTA6/PrivateBuildV8/bin/direct/v7k.pipelines','rb').read(); assert d[:8]==b'VICPSOS1'
p=8; C=collections.Counter(); X=collections.defaultdict(set)
while p+4<=len(d):
    L=struct.unpack_from('<I',d,p)[0]; r=d[p+4:p+4+L]; p+=4+L; k=r[0]; S=[(r[1+9*i],struct.unpack_from('<Q',r,2+9*i)[0]) for i in range(k)]; o=1+9*k
    if r[o]!=1: continue
    o+=1; bias=(0,0.0,0.0); fmt=None; depth=(0,0)
    while o+8<=len(r):
        t,n=struct.unpack_from('<II',r,o); b=r[o+8:o+8+n]; o+=8+n
        if t==10: bias=(struct.unpack_from('<i',b,12)[0],)+struct.unpack_from('<ff',b,16)
        elif t==16: fmt=struct.unpack_from('<I',b)[0]
        elif t in (11,21): depth=struct.unpack_from('<ii',b)
    C[(fmt,bias[0],round(bias[1],6),round(bias[2],4),depth[1])]+=1
    if fmt==118 and bias[0]: X[bias].update('%d:%016x'%s for s in S)
print('depth format | bias clamp slope | writes | pipelines')
for (f,b,c,s,w),n in sorted(C.items(),key=lambda x:(str(x[0][0]),-x[1])):
    if b or s or n>300: print(f,'|',b,c,s,'|',w,'|',n)
print('all with format 118:',sum(n for k,n in C.items() if k[0]==118),'with an offset:',sum(n for k,n in C.items() if k[0]==118 and (k[1] or k[3])))
