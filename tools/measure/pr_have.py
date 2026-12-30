"""pr_have.py <list.json,...> <tree> [title regex]: of each open pull request of Vodka Continued, how many of its added code lines a source tree has already. 12/28.
Diffs are kept in the scratchpad folder and fetched four at a time, once per head."""
import sys,re,json,os,subprocess,glob
from concurrent.futures import ThreadPoolExecutor
D='@HOME@/AppData/Local/Temp/claude/s/282039975234/scratchpad/prdiff/'
A=[x for f in sys.argv[1].split(',') for x in json.load(open(f,encoding='utf-8'))]
R=re.compile(sys.argv[3] if len(sys.argv)>3 else '.',re.I); A=[x for x in A if R.search(x['title'])]
norm=lambda l:re.sub(r'\s+','',l)
have=set()
for p in subprocess.run(['git','-C',sys.argv[2],'ls-files','crates','apps'],capture_output=True,text=True).stdout.split('\n'):
    if p.endswith(('.rs','.hlsl','.toml')):
        try: have.update(norm(l) for l in open(sys.argv[2]+'/'+p,encoding='utf-8',errors='replace'))
        except OSError: pass
def get(x):
    p=D+'%d-%s.diff'%(x['number'],x['head']['sha'][:8])
    if not os.path.exists(p): subprocess.run(['curl','-s','--max-time','60','-A','git-client','-o',p,'https://git.gtahub.st/ClemEsBot1/vodka-continued/pulls/%d.diff'%x['number']])
    return x,p
with ThreadPoolExecutor(4) as e: B=list(e.map(get,A))
out=[]
for x,p in B:
    t=open(p,encoding='utf-8',errors='replace').read() if os.path.exists(p) else ''
    if not t.startswith('diff'): out.append((-1,x,0)); continue
    L=set()
    for f in re.split(r'(?m)^diff --git ',t)[1:]:
        if not re.search(r'\.(rs|hlsl)$',f.split('\n')[0].strip()): continue
        for l in f.split('\n'):
            n=norm(l[1:])
            if l[:1]=='+' and l[:3]!='+++' and len(n)>18 and not n.startswith('//'): L.add(n)
    out.append((100*len(L&have)//max(1,len(L)),x,len(L)))
for h,x,n in sorted(out,key=lambda o:(o[0],o[1]['number'])): print('%3d%% of %5d  #%d %s'%(h,n,x['number'],x['title'][:105]))
