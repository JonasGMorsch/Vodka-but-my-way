"""12/27: views picked by a number that can differ from pixel to pixel, without the mark that says so (dxc -dumpbin text). usage: unmarked.py <file.ll>…"""
import re,sys,collections as C
for f in sys.argv[1:]:
    D={}; H=[]; phi={}
    for n,l in enumerate(open(f,errors='replace'),1):
        m=re.match(r'\s+(%[\w.]+) = (.*?)(?:\s+; .*)?$',l.rstrip('\n'))
        if not m: continue
        d,b=m[1],m[2]; D[d]=(n,b)
        q=re.search(r'createHandleFromHeap\(i32 218, i32 (\S+), i1 (\w+), i1 (\w+)\)',b)
        if q: H.append((n,d,q[1],q[2],q[3]))
    memo={}
    def why(x,depth=0):
        """the reason a value differs between lanes, or None"""
        if not x.startswith('%') or x not in D: return None
        if x in memo: return memo[x]
        memo[x]=None; n,b=D[x]; r=None
        if re.search(r'waveReadLaneFirst|waveReadLaneAt|waveActive|WaveAllTrue|waveAny|waveAll|waveActiveBallot',b): r=None
        elif re.search(r'@dx\.op\.(loadInput|textureLoad|textureGather|sample|sampleBias|sampleLevel|sampleGrad|evalSnapped|primitiveID|attributeAtVertex|waveGetLaneIndex|derivCoarse|derivFine|coverage|isHelperLane|threadId|discard)',b):
            r='%s (line %d)'%(re.search(r'@dx\.op\.(\w+)',b)[1],n)
        else:
            for y in re.findall(r'%[\w.]+',re.sub(r'%dx\.types\.\S+','',b)):
                if y==x: continue
                r=why(y,depth+1)
                if r: break
        memo[x]=r; return r
    sys.setrecursionlimit(100000)
    un=[(n,d,i,w) for n,d,i,s,u in H if s=='false' and u=='false' and (w:=why(i))]; un_s=[1 for n,d,i,s,u in H if s=='true' and u=='false' and why(i)]
    print(f.split('/')[-1],'views',sum(h[3]=='false' for h in H),'marked',sum(h[3]=='false' and h[4]=='true' for h in H),'DIFFERS WITHOUT MARK',len(un),'(samplers',len(un_s),')',C.Counter(w.split(' (')[0] for *_,w in un).most_common(4),un[:2])
