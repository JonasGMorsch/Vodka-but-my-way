"""12/27: shows what each side did to the common start: d3.py <file> [numbers]"""
import re,sys,difflib
s=open(sys.argv[1],encoding='utf-8').read(); want=set(map(int,sys.argv[2:]))
for i,m in enumerate(re.finditer(r'<<<<<<< V8\n(.*?)\|\|\|\|\|\|\| base\n(.*?)=======\n(.*?)>>>>>>> V7',s,re.S),1):
    if want and i not in want: continue
    b=m[2].split('\n')[:-1]
    def d(x):
        x=x.split('\n')[:-1]; return [l[:230] for l in list(difflib.unified_diff(b,x,n=1,lineterm=''))[2:] if not l.startswith('@@')]
    print('#%d line %d  (base %d lines)'%(i,s[:m.start()].count('\n')+1,len(b))); T,O=d(m[1]),d(m[3])
    print(' THEIRS'); print('\n'.join('  '+l for l in T)); print(' OURS'); print('\n'.join('  '+l for l in O))
