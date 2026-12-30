"""12/28: how much of a running game's largest RAM blocks was never written (reading only, one page in 16, with rests). usage: memempty.py [least MiB]"""
import sys; LEAST=int(sys.argv[1]) if len(sys.argv)>1 else 96
src=open('@WORK@/victory-cache/scripts/memmap.py').read().split("print('%d regions")[0]; exec(src)
k.ReadProcessMemory.argtypes=[C.c_void_p,C.c_void_p,C.c_void_p,C.c_size_t,C.c_void_p]; b=C.create_string_buffer(4096); Z=b'\0'*4096; tt=[]; T=time.time()
for ab,(size,ty,ap,parts) in sorted(A.items(),key=lambda z:-z[1][0]):
    if size<LEAST<<20 or ty!=0x20000 or ap==0x404: continue
    e=n=0; G={}
    for p,s in parts:
        for o in range(0,s,65536):
            t0=time.perf_counter(); ok=k.ReadProcessMemory(P,p+o,b,4096,None); tt.append(time.perf_counter()-t0); n+=1; z=(not ok) or b.raw==Z; e+=z; g=(p+o)>>24; q=G.setdefault(g,[0,0]); q[0]+=1; q[1]+=z
            if n%512==0: time.sleep(.003)
    whole=sum(q[0] for q in G.values() if q[0]==q[1])*65536>>20; g64={}
    for g,q in G.items(): r=g64.setdefault(g>>2,[0,0]); r[0]+=q[0]; r[1]+=q[1]
    print('%#14x %5d MiB in %4d parts (%#x..%#x): %3d%% of the pages looked at are empty; wholly empty stretches of 16 MiB: %4d MiB, of 64 MiB: %4d MiB'%(ab,size>>20,len(parts),parts[0][0]-ab>>20,parts[-1][0]+parts[-1][1]-ab>>20,100*e/n,whole,sum(q[0] for q in g64.values() if q[0]==q[1])*65536>>20))
tt.sort(); print('a read: %.1f us at the median; %.0f s in all'%(tt[len(tt)//2]*1e6,time.time()-T))
