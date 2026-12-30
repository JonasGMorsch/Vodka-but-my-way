from pe import *
import subprocess,re,bisect,sys
d=struct.unpack_from('<II',b,pe+24+112+24); o=off(d[0]); FN=sorted(struct.unpack_from('<III',b,o+12*i) for i in range(d[1]//12)); ST=[x[0] for x in FN]
def fn(r): i=bisect.bisect_right(ST,r)-1; return FN[i] if FN[i][0]<=r<FN[i][1] else None
def dis(a,e):
    t=subprocess.run([r'C:\Program Files\LLVM\bin\llvm-objdump.exe','-d','--no-show-raw-insn','-M','intel','--start-address=%#x'%(BASE+a),'--stop-address=%#x'%(BASE+e),F],capture_output=True,text=True).stdout
    return [(int(m[1],16)-BASE,re.sub(r'\s*<.*?>','',m[2].replace('\t',' '))) for m in re.finditer(r'^\s*([0-9a-f]+):\s+(.*)$',t,re.M)]
QPC={0x865b8}
if __name__=='__main__':
    seen={}
    def walk(r,depth,path):
        f=fn(r)
        if not f or f[0] in seen or depth>3: return
        L=dis(f[0],f[1]); seen[f[0]]=path
        for x,s in L:
            m=re.search(r'# (0x[0-9a-f]+)',s)
            if m and int(m[1],16)-BASE==0x6793550: print('QPC at %x in %x, by %s'%(x,f[0],' > '.join('%x'%p for p in path+[f[0]])))
            m=re.match(r'(?:call|jmp) (0x[0-9a-f]+)$',s)
            if m and depth<int(sys.argv[2]): walk(int(m[1],16)-BASE,depth+1,path+[f[0]])
    walk(int(sys.argv[1],16),0,[]); print(len(seen),'functions looked at')
