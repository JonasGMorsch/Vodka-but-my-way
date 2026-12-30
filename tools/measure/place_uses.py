# 12/27: follows a context's place (ctx+0x12190) from every load through its function (llvm-objdump's text), and names each use that is not "index of the
# 8-byte table of a texture's record". usage: place_uses.py <image> [offset hex]
import sys,struct,re,collections,bisect,subprocess
from concurrent.futures import ThreadPoolExecutor
IMG=sys.argv[1]; D=int(sys.argv[2],16) if len(sys.argv)>2 else 0x12190; OD=r'C:\Program Files\LLVM\bin\llvm-objdump.exe'
d=open(IMG,'rb').read(); pe=struct.unpack_from('<I',d,60)[0]; ns=struct.unpack_from('<H',d,pe+6)[0]; oh=struct.unpack_from('<H',d,pe+20)[0]
sec=[struct.unpack_from('<IIII',d,pe+24+oh+40*i+8) for i in range(ns)]; off=lambda r: next(q[3]+r-q[1] for q in sec if q[1]<=r<q[1]+max(q[0],q[2]))
xr,xs=struct.unpack_from('<II',d,pe+24+112+24); o=off(xr); fn=sorted(struct.unpack_from('<III',d,o+12*i) for i in range(xs//12)); st=[x[0] for x in fn]
t=sec[0]; code=d[t[3]:t[3]+t[2]]; fs=set(); loose=[]
for m in re.finditer(re.escape(struct.pack('<I',D)),code):
    r=t[1]+m.start(); k=bisect.bisect_right(st,r)-1
    if k>=0 and r<fn[k][1]: fs.add(k)
    else:
        a=code.rfind(b'\xcc\xcc',0,m.start()); loose.append((t[1]+a+2,r+0x70))
W={}
for a,b,c,e in [('rax','eax','ax','al'),('rbx','ebx','bx','bl'),('rcx','ecx','cx','cl'),('rdx','edx','dx','dl'),('rsi','esi','si','sil'),('rdi','edi','di','dil'),('rbp','ebp','bp','bpl')]:
    for n,x in ((8,a),(4,b),(2,c),(1,e)): W[x]=(a,n)
for i in range(8,16):
    for s,n in(('',8),('d',4),('w',2),('b',1)): W[f'r{i}{s}']=(f'r{i}',n)
kinds=collections.Counter(); odd=[]; writes=[]
def text(rng):
    out=subprocess.run([OD,'-d','--no-show-raw-insn','--x86-asm-syntax=intel',f'--start-address={0x140000000+rng[0]:#x}',f'--stop-address={0x140000000+rng[1]:#x}',IMG],capture_output=True,text=True).stdout
    for l in out.splitlines():
        m=re.match(r'\s*([0-9a-f]{9}):\s+(\S+)\s*([^#<]*)',l)
        if m: yield int(m[1],16)-0x140000000,m[2],m[3].strip()
def walk(rng,label,ins):
    taint={}; slots={}; a,b=rng
    for at,mn,op in ins:
        ops=[x.strip() for x in re.split(r',(?![^\[]*\])',op)] if op else []
        R=lambda x: W.get(x,(None,0))
        mem=next((x for x in ops if '[' in x),None); inside=re.search(r'\[(.*)\]',mem)[1] if mem else ''; regs=[W[x][0] for x in re.findall(r'\b[a-z][a-z0-9]+\b',inside) if x in W]
        dsp=re.search(r'\+ (0x[0-9a-f]+|\d+)$',inside); dsp=int(dsp[1],0) if dsp else 0; dst,dn=R(ops[0]) if ops else (None,0); say=f'{mn} {op}'
        if mem and dsp==D and 'rsp' not in inside:
            if ops[0]==mem and mn.startswith(('mov','vmov','inc','add')): writes.append((at,label,say)); continue
            if mn in('mov','movsxd') and dn>=4: taint[dst]=1; kinds['loads']+=1; continue
            odd.append((at,label,'loaded: '+say)); 
            if dst: taint[dst]=1
            continue
        rspd=dsp if mem and 'rsp' in inside and not [r for r in regs] else None
        srcs=[x for x in (ops if mn in('cmp','test','push') else ops[1:]) if '[' not in x and R(x)[0] in taint]
        hit=[r for r in regs if r in taint]
        if hit:
            if mn=='lea': taint[dst]=1; kinds['lea']+=1; continue
            if dsp in(0x84,0x88) and ('8*' in inside): kinds['table']+=1
            elif dsp in(0x84,0x88,0) : kinds['by address']+=1
            else: odd.append((at,label,say))
            if dst in taint and mn not in('cmp','test'): taint.pop(dst)
            continue
        if srcs:
            if mn in('mov','movsxd','cdqe') and dst:
                taint[dst]=1
                if dn<4: odd.append((at,label,say))
                continue
            if mn=='mov' and rspd is not None: slots[rspd]=1; kinds['kept on the stack']+=1; continue
            if mn in('add','or') and dst: taint[dst]=1; kinds['add']+=1; continue
            odd.append((at,label,say))
        elif mn=='mov' and rspd in slots and dst: taint[dst]=1; continue
        if mn=='mov' and rspd in slots and ops[0]==mem: slots.pop(rspd)
        if mn.startswith('call') or (mn=='jmp' and re.match('0x',ops[0]) and not a<=int(ops[0],16)-0x140000000<b):
            args=[r for r in('rcx','rdx','r8','r9') if r in taint]
            if args: odd.append((at,label,f'handed on in {args}: {mn} {int(ops[0],16)-0x140000000:x}' if ops[0].startswith('0x') else say))
            for r in('rax','rcx','rdx','r8','r9','r10','r11'): taint.pop(r,None)
            continue
        if mn in('add','shl','imul','inc','sub') and dst in taint: continue
        if dst in taint and mn not in('cmp','test','push'): taint.pop(dst)
jobs=[(fn[k][:2],'%x'%fn[k][0]) for k in sorted(fs)]+[(r,'loose %x'%r[0]) for r in sorted(set(loose))]
with ThreadPoolExecutor(12) as ex: T=list(ex.map(lambda j: list(text(j[0])),jobs))
for j,i in zip(jobs,T): walk(j[0],j[1],i)
print(len(fs),'functions,',len(set(loose)),'loose |',dict(kinds)); print('WRITES'); [print('  %x %s | %s'%w) for w in writes]
print('OTHER USES',len(odd)); [print('  %x %s | %s'%w) for w in odd]
