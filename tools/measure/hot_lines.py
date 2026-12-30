"""Hottest source lines of our exe on given threads kinds, from a `profile` samples text, resolved by llvm-symbolizer (env BASE = image base). (12/23)
usage: py -3.11 -I hot_lines.py <samples.txt> <exe> <pdb dir> <fps> [rows=60] [func substring]"""
import sys,collections,subprocess,struct,re,tempfile,os
sp,exe,pdb,fps=sys.argv[1:5]; fps=float(fps); rows=int(sys.argv[5]) if len(sys.argv)>5 else 60; want=sys.argv[6] if len(sys.argv)>6 else ''
A=collections.Counter(); fn={}; t0=t1=None
for l in open(sp,encoding='utf-8',errors='replace'):
    if 'SampledProfile' not in l[:40]: continue
    p=l.split(',',7)
    if not p[1].strip().isdigit(): continue
    t=int(p[1]); t0=t0 or t; t1=t
    f=p[7].rsplit(',',2)[0].strip()
    if f.startswith('larp-134-v6.exe!') and 'thread_start' in p[6] and 'title_start' not in p[6] and want in f: a=int(p[4],16); A[a]+=1; fn[a]=f[16:]
fr=(t1-t0)/1e6*fps
# image base: from the dump's own function names is not possible; pass via env BASE
base=int(os.environ['BASE'],16)
import json
from concurrent.futures import ThreadPoolExecutor
top=[a for a,_ in A.most_common(int(os.environ.get('ADDRS','12000')))]; N=24
def sym(part):
    return subprocess.run([r'C:\Program Files\LLVM\bin\llvm-symbolizer.exe','--obj='+exe,'--relative-address','--output-style=JSON','--inlines'],input='\n'.join(hex(a-base) for a in part),capture_output=True,text=True,errors='replace').stdout.splitlines()
parts=[sorted(top)[k*len(top)//N:(k+1)*len(top)//N] for k in range(N)]; top=[a for q in parts for a in q]
with ThreadPoolExecutor(N) as ex: o='\n'.join(l for r in ex.map(sym,parts) for l in r)
L=collections.Counter(); I=collections.Counter()
for a,l in zip(top,o.splitlines()):
    S=json.loads(l).get('Symbol') or [{}]
    here=[x for x in S if 'larp' in (x.get('FileName') or '')]   # innermost line of our own source, then its caller line
    k=' < '.join('%s:%s'%(re.split(r'[\\/]',x['FileName'])[-1],x['Line']) for x in here[:3]) or '?'
    leaf=(S[0].get('FunctionName') or '?')[-44:]
    L[(fn[a][:46],k,leaf)]+=A[a]
print('%.1f of %.1f ms/frame resolved'%(sum(L.values())/fr,sum(A.values())/fr))
for (f,k,z),c in L.most_common(rows): print('%6.2f  %-46s %-60s %s'%(c/fr,f,k,z))
