# 12/27: the threads of a stack file (hang_look.sh) that are in the title's or the runner's own code and not idle, as chains of title offsets. usage: hang_title.py <hang-*.txt>
import re,sys
s=open(sys.argv[1],errors='replace').read(); P=re.split(r'\n(?=[.#]?\s*\d+\s+Id: )',s); seen={}
m=re.search(r'start\s+end\s+module name.*?([0-9a-f`]+)\s+[0-9a-f`]+\s+larp_image',s,re.S)
for p in P:
    n=re.match(r'[.#]?\s*(\d+)\s+Id: \S+ Suspend: \d+ Teb: \S+ \S+\s*(".*")?',p)
    if not n: continue
    L=[re.sub(r'<.*?>','',x.strip()) for x in p.splitlines()[2:] if x.strip()]
    if not any('larp_image' in x for x in L): continue
    L=[re.sub(r'larp_image_\w+(!\w+)?','T',x).replace('larp_134_v6!','') for x in L if not re.match(r'(KERNEL32|KERNELBASE|std::|core::|alloc::)',x)]
    seen.setdefault(' < '.join(L),[]).append(n[1])
for k,v in sorted(seen.items(),key=lambda x:-len(x[1])): print(len(v),'x',v[:9],k[:520])
