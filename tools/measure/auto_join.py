"""12/27: joins clashes where both sides only ADDED (nothing of the common start in between), with whole brackets. auto_join.py <tree's hustler-pc> ; the rest is printed with its base text by show=1"""
import subprocess,sys,os,re,glob
R='@WORK@/GTA6/PrivateBuildV8/source'; T=sys.argv[1]; show=len(sys.argv)>2; only=sys.argv[3:] 
def g(ref,p): return subprocess.run(['git','-C',R,'cat-file','blob',ref+':'+p],capture_output=True).stdout
P=re.compile(r'<<<<<<< V8\n(.*?)\|\|\|\|\|\|\| base\n(.*?)=======\n(.*?)>>>>>>> V7[^\n]*(?:\n|$)',re.S)
def bal(s):
    s=re.sub(r"//[^\n]*|\"(?:\\.|[^\"\\])*\"|'(?:\\.|[^'\\])'",'',s); return s.count('{')-s.count('}')
total=0
for f in sorted(glob.glob(T+'/src/**/*.rs',recursive=True)):
    if '<<<<<<< V8' not in open(f,encoding='utf-8',errors='replace').read(): continue
    q=f.replace('\\','/')[len(T)+1:]; tmp=T+'/../../target-merge'; os.makedirs(tmp,exist_ok=True); n=[]
    for k,(a,b) in dict(t=('community/main','native/crates/hustler-pc/'),b=('31bbf880','crates/hustler-pc/'),o=('v7/latest','crates/hustler-pc/')).items(): open(tmp+'/'+k,'wb').write(g(a,b+q)); n.append(tmp+'/'+k)
    s=subprocess.run(['git','merge-file','-p','--diff3','-L','V8','-L','base','-L','V7',*n],capture_output=True).stdout.decode('utf-8')
    done=[0]
    def join(m):
        h,b,v=m[1],m[2],m[3]
        if b.strip(): return m[0]
        H,V=h.strip('\n'),v.strip('\n')
        if not H.strip(): done[0]+=1; return v
        if not V.strip(): done[0]+=1; return h
        after=s[m.end():]; before=s[:m.start()].rstrip('\n').split('\n')[-1]; x=bal(h)
        if x!=bal(v): return m[0]
        mid='\n'
        if x==0:
            if h.rstrip().endswith(('}',';')) and 'fn ' in h: mid='\n\n'
        elif x>0:
            # what closes both stands behind the clash
            c=after.split('\n'); need=[]; k=0; bb=x
            while bb>0 and k<len(c): need.append(c[k]); bb+=bal(c[k]); k+=1
            mid='\n'+'\n'.join(need)+'\n\n'
            if before.strip().startswith('#['): mid+=before+'\n'
        else: return m[0]
        done[0]+=1; return H+mid+V+'\n'
    s2=P.sub(join,s); left=P.findall(s2); total+=len(left); open(f,'w',encoding='utf-8',newline='').write(s2); print('## %s joined %d, left %d'%(q,done[0],len(left)))
    if show and (not only or any(o in q for o in only)):
        for i,(h,b,v) in enumerate(left,1): print('#%d\nTHEIRS\n%sBASE\n%sOURS\n%s'%(i,h,b,v))
print('left',total)
