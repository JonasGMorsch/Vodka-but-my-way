"""12/27: every V7 commit since the common base against Vodka Continued and V8.  ledger8.py > V8-LEDGER.tsv
own = lines the commit added that are still in V7 and not in the base; there = of those in Vodka Continued's main program or native renderer; v8 = of those in the merge."""
import subprocess,re,collections,sys
R='@WORK@/GTA6/PrivateBuildV8/source'
def g(*a): return subprocess.run(['git','-C',R,*a],capture_output=True).stdout.decode('utf-8','replace')
B=g('merge-base','v7/latest','community/main').strip(); V8=sys.argv[1] if len(sys.argv)>1 else 'HEAD'
def lines(ref):
    # all source lines of a tree, by trimmed text
    names=[n for n in g('ls-tree','-r','--name-only',ref).split('\n') if re.search(r'\.(rs|hlsl|c|h|cpp|ps1|py|toml|json|views|txt)$',n) and not n.startswith(('launcher','website','docs','patches/generated'))]
    p=subprocess.Popen(['git','-C',R,'cat-file','--batch'],stdin=subprocess.PIPE,stdout=subprocess.PIPE); inp=''.join(ref+':'+n+'\n' for n in names).encode()
    out,_=p.communicate(inp); S=collections.Counter(); i=0
    while i<len(out):
        j=out.index(b'\n',i); h=out[i:j].split(); 
        if h[-1]==b'missing': i=j+1; continue
        n=int(h[2]); S.update(x.strip() for x in out[j+1:j+1+n].decode('utf-8','replace').split('\n')); i=j+2+n
    return S
def solid(x): return len(x)>=12 and re.search(r'[A-Za-z]{3}',x) and not x.startswith(('//','/*','*','#[test','#[cfg','use '))
base,theirs,v7,v8=[lines(r) for r in(B,'community/main','v7/latest',V8)]
print('hash\tdate\tfiles\town\tthere%\tv8%\tsubject'); tot=[0,0,0]; lost=collections.Counter(); who=collections.defaultdict(list)
for h in g('rev-list','--no-merges','--reverse',B+'..v7/latest').split():
    d=g('show','--format=%h|%ad|%s','--date=format:%m/%d','-U0','--no-renames',h); head,_,d=d.partition('\n'); a,dt,s=head.split('|',2)
    files=set(re.findall(r'^\+\+\+ b/(\S+)',d,re.M)); hust=sum('hustler' in f for f in files)
    if len(files)>150: print(a,dt,len(files),'import','','',s,sep='\t'); continue
    add={x[1:].strip() for x in d.split('\n') if x.startswith('+') and not x.startswith('+++')}
    own=[x for x in add if solid(x) and x in v7 and x not in base]
    t=sum(x in theirs for x in own); e=[x for x in own if x not in v8]
    for x in e: lost[x]+=1; who[x].append(a)
    tot[0]+=len(own); tot[1]+=t; tot[2]+=len(own)-len(e)
    print(a,dt,'%d%s'%(len(files),'D' if hust*2>len(files) else ''),len(own),'%d'%(100*t/len(own)) if own else '-','%d'%(100*(len(own)-len(e))/len(own)) if own else '-',s,sep='\t')
print('# total own %d, there %d, in v8 %d, lost lines %d'%(*tot,len(lost)),file=sys.stderr)
open('@WORK@/GTA6/PrivateBuildV8/logs/lost-lines.txt','w',encoding='utf-8').write('\n'.join('%s\t%s'%(','.join(who[x]),x) for x in lost))
