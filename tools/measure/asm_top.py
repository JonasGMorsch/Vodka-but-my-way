"""Hottest instructions of one of our functions with the code around them. (12/24)
usage: py -3.11 -I asm_top.py <exe with pdb beside> <fps> <dump> <function substring> [spots] [before] [after]"""
import sys,re,subprocess,collections as C
exe,fps,p,w=sys.argv[1],float(sys.argv[2]),sys.argv[3],sys.argv[4]; k,b,a=[int(x) for x in (sys.argv[5:8]+['4','14','4'][len(sys.argv[5:8]):])]
R=C.Counter(); base=None; t0=t1=None
for l in open(p,encoding='utf-8',errors='replace'):
    h=l[:40]
    if 'SampledProfile' in h:
        q=l.split(',',7)
        if q[1].strip().isdigit():
            t1=int(q[1]); t0=t0 or t1
            if 'larp-134-v6.exe (' in q[2]: R[int(q[4],16)]+=1
    elif base is None and 'I-DC' in h and 'larp-134-v6.exe"' in l: base=int(re.search(r'\),\s*(0x[0-9a-f]+)',l)[1],16)
u=.25/((t1-t0)/1e6*fps); B='C:/Program Files/LLVM/bin/'; IB=0x140000000
r=[x-base for x in R if 0<=x-base<0x6000000]
o=subprocess.run([B+'llvm-symbolizer.exe','--obj='+exe,'--no-inlines','--output-style=GNU','--functions=linkage']+[],input='\n'.join(hex(x+IB) for x in r),capture_output=True,text=True).stdout.split('\n')
F=C.Counter(); n={}
for i,x in enumerate(r):
    f=o[2*i] if 2*i<len(o) else '?'; n[x]=f
    if w in f: F[x]+=R[x+base]
print('%.2f ms in %s'%(sum(F.values())*u,w), {n[x] for x in F} if len({n[x] for x in F})<4 else '')
for x,c in F.most_common(k):
    d=subprocess.run([B+'llvm-objdump.exe','-d','-l','--no-show-raw-insn','--x86-asm-syntax=intel','--start-address=%#x'%(x+IB-b*6),'--stop-address=%#x'%(x+IB+a*6),exe],capture_output=True,text=True).stdout.split('\n')
    print('--- %.2f ms at %x'%(c*u,x)); 
    for l in d[6:]: print(('>>' if l.strip().startswith('%x:'%(x+IB)) else '  ')+re.sub(r'.*[\\/](?=[\w.]+:\d)','      ; ',l)[:130]+('   %.2f'%(F.get(int(l.split(':')[0],16)-IB,0)*u) if re.match(r'\s*14[0-9a-f]+:',l) else ''))
