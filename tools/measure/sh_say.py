"""Sums the shader byte test's lines of a bench tag. usage: py -3 -I sh_say.py <tag>"""
import re,sys,collections
B='@WORK@/GTA6/PrivateBuildV6/'; I=open(B+'logs/ab-interleave.txt','rb').read().replace(b'\0',b'').decode('utf-8','replace')
for n,r in re.findall(r'(?m)^(%s-\S+) .*?run=(\S+)'%re.escape(sys.argv[1]),I):
    C=collections.Counter(); nz=0; D=[]
    for l in open(B+'benchmarks/'+r+'/victory.log',encoding='utf-8',errors='replace'):
        m=re.search(r'shadow: (SAME|DIFFERENT) .*?place="([^"]*)".*?bytes=(\d+) nonzero_bytes=(\d+) differ=(\d+)',l)
        if m: C[m[1],m[2],int(m[4])>0]+=1; nz+=int(m[4])>0; D+= [l[28:300]] if m[1]=='DIFFERENT' else []
        elif 'shadowtest' in l: print('  ',l[28:200].strip())
    print(n,r,'(verdict, place, has content):',dict(C)); print(*D[:3],sep='\n')
