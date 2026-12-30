"""Disassemble a stretch of the title: tdis.py <rva> <bytes> ... (12/26). Names larp's known places."""
import subprocess,sys,struct,os,tempfile,re
IMG='@WORK@/GTA6/PrivateBuildV6/cache/images/larp-image-b99f876b74d4a77f.dll'
B=0x180000000
I=open(IMG,'rb'); h=I.read(4096); pe=struct.unpack_from('<I',h,60)[0]; B=struct.unpack_from('<Q',h,pe+24+24)[0]
H=open('@WORK@/runners/vodka077v5/crates/larp-game/src/hooks.rs',encoding='utf-8').read(); K={}
for m in re.finditer(r'(\w+): (?:Function \{\s*rva: )?0x([0-9A-F_]{4,})',H): K.setdefault(int(m[2].replace('_',''),16),m[1])
a=sys.argv[1:]
for r,n in zip(a[::2],a[1::2]):
    r=int(r,16); n=int(n,0)
    t=subprocess.run(['C:/Program Files/LLVM/bin/llvm-objdump.exe','-d','--no-show-raw-insn','--x86-asm-syntax=intel','--start-address=%#x'%(B+r),'--stop-address=%#x'%(B+r+n),IMG],capture_output=True,text=True).stdout
    print('=== %x'%r)
    for l in t.splitlines():
        m=re.match(r'\s*([0-9a-f]+):\s+(.*)',l)
        if not m: continue
        x=int(m[1],16)-B; s=re.sub(r'\s+',' ',m[2])
        def f(q):
            v=int(q[0],16)-B; return '%x%s'%(v,'='+K[v] if v in K else '') if 0<v<0xc000000 else q[0]
        print('%x: %s'%(x,re.sub(r'0x1[0-9a-f]{8}\b',f,s)))
