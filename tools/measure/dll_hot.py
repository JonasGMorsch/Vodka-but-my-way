"""Hot addresses in one system dll within the game: ms per frame by address, with its disassembly. (12/24)
usage: py -3.11 -I dll_hot.py <dll path> <fps> <dump.txt> [rows]"""
import sys,re,collections,subprocess
dll,fps,p=sys.argv[1],float(sys.argv[2]),sys.argv[3]; rows=int(sys.argv[4]) if len(sys.argv)>4 else 40
name=dll.replace('/','\\').split('\\')[-1].lower(); R=collections.Counter(); T=collections.Counter(); base=end=t0=t1=None
for l in open(p,encoding='utf-8',errors='replace'):
    k=l[:40]
    if 'SampledProfile' in k:
        q=l.split(',')
        if q[1].strip().isdigit():
            t1=int(q[1]); t0=t0 or t1
            if 'larp-134-v6.exe (' in q[2]: R[int(q[4],16)]+=1
    elif base is None and 'I-DC' in k and 'larp-134-v6' in l and name in l.lower():
        m=re.search(r'\),\s*(0x[0-9a-f]+),\s*(0x[0-9a-f]+)',l); base,end=int(m[1],16),int(m[2],16)
u=.25/((t1-t0)/1e6*fps); H={a-base:c*u for a,c in R.items() if base<=a<end}
print('%.2f ms/frame'%sum(H.values()))
d=subprocess.run([r'C:\Program Files\LLVM\bin\llvm-objdump.exe','-d','--no-show-raw-insn',dll],capture_output=True,text=True).stdout.splitlines()
ib=int(re.search(r'ImageBase\s+([0-9a-fA-F]+)',subprocess.run([r'C:\Program Files\LLVM\bin\llvm-objdump.exe','-p',dll],capture_output=True,text=True).stdout)[1],16)
I=[]
for l in d:
    m=re.match(r'\s*([0-9a-f]+):\s+(.*)',l)
    if m: I.append((int(m[1],16)-ib,m[2].replace('\t',' ')))
top=sorted(H.items(),key=lambda x:-x[1])[:rows]; show=set()
at={a:i for i,(a,_) in enumerate(I)}
for a,_ in top:
    if a in at: show|=set(range(max(0,at[a]-3),at[a]+2))
last=None
for i in sorted(show):
    if last is not None and i!=last+1: print('   ...')
    last=i; a,t=I[i]; print('%7.2f  %x: %s'%(H.get(a,0),a,t[:90]))
