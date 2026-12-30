"""A title function's code from..to (rva). usage: dump_fn.py <image> <from> <to>"""
import sys,struct,subprocess,re
p,a,b=sys.argv[1],int(sys.argv[2],16),int(sys.argv[3],16); f=open(p,'rb').read(4096); pe=struct.unpack_from('<I',f,60)[0]; pref=struct.unpack_from('<Q',f,pe+48)[0]
t=subprocess.run(['C:/Program Files/LLVM/bin/llvm-objdump.exe','-d','--no-show-raw-insn','--x86-asm-syntax=intel','--start-address='+hex(pref+a),'--stop-address='+hex(pref+b),p],capture_output=True,text=True,errors='replace').stdout
for l in t.split('\n'):
    m=re.match(r'\s*([0-9a-f]+):\s*(.*)',l)
    if m: print('%x %s'%(int(m[1],16)-pref,re.sub(r'<.*?>','',m[2].replace('\t',' ')).replace('0x14','0x14')))
