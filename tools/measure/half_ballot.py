"""12/26: compute (and mesh) programs of a pack that ask a wave ballot and never read its second word, with a group over 32 threads and no WaveSize(32): in a wave of 64 the lanes 32-63 are never found. half_ballot.py <pack>"""
import struct,sys,re,subprocess,os,collections,json; sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
from concurrent.futures import ThreadPoolExecutor
f,R=regs.rows(sys.argv[1]); O='@WORK@/victory-cache/rga/ballot'; os.makedirs(O,exist_ok=True); DX='C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/dxc.exe'
W=set(x[:16] for x in os.listdir('@WORK@/runners/hustler/run/own/pack/v7/written') if x.endswith('.dxil')); J=[]
for k,row in R.items():
    if k[1] not in(3,4): continue
    b=regs.code(f,row); 
    # (SFI0: bit 14 says that it uses waves)
    q=b.find(b'SFI0'); fl=struct.unpack_from('<Q',b,q+8)[0] if q>0 else 1<<14
    if fl>>14&1: J.append((k,b))
print(len(J),'programs',flush=True)
def one(j):
    k,b=j; p=f'{O}/{k[0]:016x}.{k[1]}'; 
    open(p,'wb').write(b); t=subprocess.run([DX,'-dumpbin',p],capture_output=True).stdout.decode('utf-8','replace'); os.remove(p)
    bal=re.findall(r'(%\S+) = call %dx\.types\.fouri32 @dx\.op\.waveActiveBallot',t)
    if not bal: return None
    g=re.search(r'; NumThreads=\((\d+),(\d+),(\d+)\)',t); th=1
    if g: th=int(g[1])*int(g[2])*int(g[3])
    e=re.search(r'!dx\.entryPoints = !\{!(\d+)',t); ws=re.search(r'i32 (?:11|23), !(\d+)[,}]',t); w=None
    if ws:
        m=re.search(r'^!'+ws[1]+r' = !\{(.*)\}',t,re.M); w=m and [int(x) for x in re.findall(r'i32 (\d+)',m[1])]
    half=sum(1 for x in bal if re.search(r'extractvalue %dx\.types\.fouri32 '+re.escape(x)+r', 0\b',t) and not re.search(r'extractvalue %dx\.types\.fouri32 '+re.escape(x)+r', 1\b',t))
    return k,th,w,len(bal),half
c=collections.Counter(); bad=[]
with ThreadPoolExecutor(3) as x:
    for r in x.map(one,J):
        if not r: continue
        k,th,w,n,h=r; c['with ballots']+=1
        if h and th>32 and not(w and w[0]==32 and max(w)==32): bad.append((f'{k[0]:016x}',k[1],th,w,n,h)); c['half, over 32 threads, not held to 32']+=1
print(dict(c))
for b in bad: print(*b,'written' if b[0] in W else 'ours',' '.join(regs.NAMES.get(b[0],['?'])[1:]).strip()[:70])
