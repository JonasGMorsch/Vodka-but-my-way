"""12/27: three-way merge of our direct renderer into Vodka Continued's (native/crates/hustler-pc); common start 31bbf880. native_merge.py <out dir>   prints per file: clean / clashes / ours only / theirs only"""
import subprocess,sys,os,re
R='@WORK@/GTA6/PrivateBuildV8/source'; O=sys.argv[1]
def g(*a): return subprocess.run(['git','-C',R,*a],capture_output=True).stdout
def tree(ref,p): return {l.split('\t')[1][len(p):]:l.split()[2] for l in g('ls-tree','-r',ref,p).decode().split('\n') if l}
b=tree('31bbf880','crates/hustler-pc/'); o=tree('v7/latest','crates/hustler-pc/'); t=tree('community/main','native/crates/hustler-pc/')
print(len(b),len(o),len(t)); n=dict(same=0,ours=0,theirs=0,clean=0,clash=0)
for f in sorted(set(b)|set(o)|set(t)):
    x,y,z=b.get(f),o.get(f),t.get(f); w=os.path.join(O,f); os.makedirs(os.path.dirname(w),exist_ok=True)
    def put(h): open(w,'wb').write(g('cat-file','blob',h))
    if y==z:
        if y: put(y); n['same']+=1
    elif x==z:
        n['ours']+=1; print('OURS  ',f,'new' if not x else 'gone' if not y else ''); y and put(y)
    elif x==y:
        n['theirs']+=1; z and put(z)
    elif not(y and z): print('SPLIT ',f,'base' if x else '-','ours' if y else 'ours gone','theirs' if z else 'theirs gone'); put(y or z)
    else:
        P=[]
        for k,h in zip('obt',(y,x,z)):
            p=os.path.join(O,'.'+k); open(p,'wb').write(g('cat-file','blob',h) if h else b''); P.append(p)
        r=subprocess.run(['git','merge-file','-p','-L','V8','-L','base','-L','V7',P[2],P[1],P[0]],capture_output=True); open(w,'wb').write(r.stdout); c=len(re.findall(rb'^<<<<<<< ',r.stdout,re.M)); n['clash' if c else 'clean']+=1; print('CLASH %3d'%c if c else 'clean    ',f)
for k in 'obt':
    try: os.remove(os.path.join(O,'.'+k))
    except OSError: pass
print(n)
