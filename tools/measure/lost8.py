"""lost8.py [then] [now]: code lines of ours that V8 had at one commit and has nowhere at a later one, by file and by our commit. Finds what a merge took away. 12/28.
Default: v8d (6ec289bd) against v8/next-beta. Also: V7's own lines (878a1ca1 and 92425117 since 330ec304) against now."""
import subprocess,re,sys,collections
G=['git','-C','@WORK@/GTA6/PrivateBuildV8/prs/direct']
def run(*a): return subprocess.run(G+list(a),capture_output=True).stdout.decode('utf-8','replace')
norm=lambda l:re.sub(r'\s+','',l)
P=['crates','apps']
def lines(c):
    H=collections.defaultdict(set)
    names=[f for f in run('ls-tree','-r','--name-only',c,'--',*P).split('\n') if f.endswith(('.rs','.hlsl'))]
    p=subprocess.run(G+['cat-file','--batch'],input='\n'.join(c+':'+f for f in names).encode(),capture_output=True).stdout; i=0
    for f in names:
        j=p.index(b'\n',i); n=int(p[i:j].split()[-1]); body=p[j+1:j+1+n].decode('utf-8','replace'); i=j+2+n
        for l in body.split('\n'):
            k=norm(l)
            if len(k)>18 and not k.startswith('//'): H[k].add(f)
    return H
now=sys.argv[2] if len(sys.argv)>2 else 'v8/next-beta'; then=sys.argv[1] if len(sys.argv)>1 else '6ec289bd'
N=lines(now); T=lines(then); O=lines('community/next-release'); B=lines('330ec304')
gone=[(k,f) for k,f in T.items() if k not in N and k not in B]
C=collections.Counter(sorted(f)[0] for k,f in gone); print('lines of',then,'nowhere in',now,':',len(gone)); 
for f,n in C.most_common(30): print('%5d %s'%(n,f))
for tip in ('878a1ca1','92425117','01433074'):
    V=lines(tip); own=[k for k in V if k not in B]; miss=[(k,V[k]) for k in own if k not in N]
    print('V7',tip,'own lines',len(own),'missing now',len(miss),'(%.1f%% in)'%(100-100*len(miss)/max(1,len(own)))); D=collections.Counter(sorted(f)[0] for k,f in miss)
    print('   ',D.most_common(12))
open('@WORK@/victory-cache/logs/lost8.txt','w',encoding='utf-8').write('\n'.join('%s\t%s'%(sorted(f)[0],k) for k,f in sorted(gone,key=lambda x:sorted(x[1])[0])))
V=lines('878a1ca1'); W=open('@WORK@/victory-cache/logs/lost8-v7.txt','w',encoding='utf-8')
for k,f in sorted(((k,sorted(f)[0]) for k,f in V.items() if k not in B and k not in N),key=lambda x:x[1]): W.write('%s\t%s\n'%(f,k))
