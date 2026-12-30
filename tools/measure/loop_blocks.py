"""What the blocks loaded over and over hold (12/26). usage: loop_blocks.py <levels.rpf> [reads file]"""
import sys,zlib,re,collections as C
f=open(sys.argv[1],'rb'); p=sys.argv[2] if len(sys.argv)>2 else '@WORK@/victory-cache/reads.txt'
R=[l.split() for l in open(p,encoding='utf-8',errors='replace')]; R=[(int(a[0])/1e3,a[1],int(a[2]),int(a[3]),int(a[4]),int(a[5],16),int(a[6],16)) for a in R if len(a)==8]
A=set(); 
for l in open(p+'.lives'):
    a=l.split()
    if a and a[0]=='a': A.add(int(a[2],16))
T=C.defaultdict(list); [T[r[1:5]].append(r) for r in R]; L=sorted([(k,v) for k,v in T.items() if len(v)>15 and k[0]=='levels.rpf'],key=lambda x:x[0][1])
print(len(L),'blocks')
for k,v in L[:int(sys.argv[3]) if len(sys.argv)>3 else 60]:
    f.seek(k[1]); d=f.read(k[2])
    try: d=zlib.decompressobj(-15).decompress(d) if v[0][5]&1 else d
    except Exception as e:
        try: d=zlib.decompress(d)
        except Exception as e2: d=b''; print('  not unpacked',e2)
    s=[x.decode() for x in re.findall(rb'[A-Za-z][A-Za-z0-9_./ \-]{5,60}',d[:1<<20])]
    print('%12d %8d -> %8d x%3d opt %x in arena %d | %s | %s'%(k[1],k[2],k[3],len(v),v[0][5],sum(r[6] in A for r in v),d[:16].hex(),' '.join(s[:7])[:150]))
