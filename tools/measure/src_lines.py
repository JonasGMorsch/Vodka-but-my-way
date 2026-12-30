"""Samples of one of our functions by source line (12/26): the line in the function itself, and the innermost inlined place; and the hottest instructions.
usage: src_lines.py <pack> <fps> <exe with its pdb beside> <regex of the function> [rows]"""
import os,pickle,re,sys,subprocess,struct,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); exe=sys.argv[3]; R=re.compile(sys.argv[4]); ROW=int(sys.argv[5]) if len(sys.argv)>5 else 40
F,st,cs=D['F'],D['st'],D['cs']; u=1/((max(c[0] for c in cs)-min(c[0] for c in cs))/1e6*fps); SY='C:/Program Files/LLVM/bin/llvm-symbolizer.exe'
f=open(exe,'rb').read(); pe=struct.unpack_from('<I',f,60)[0]; pref=struct.unpack_from('<Q',f,pe+48)[0]; size=struct.unpack_from('<I',f,pe+80)[0]
sam=[(int(ip,16),re.sub(r'<.*','',F[st[k][0]].split('!',1)[1])) for k,ip in zip(D['sm'],D['ip']) if st.get(k) and F[st[k][0]].startswith(os.environ.get('EXE','larp-134'))]
def sym(rvas,inl=True):
    o=subprocess.run([SY,'--obj='+exe,'--demangle','--inlines' if inl else '--no-inlines','--output-style=LLVM'],input='\n'.join(hex(pref+r) for r in rvas)+'\n',capture_output=True,text=True,encoding='utf-8',errors='replace').stdout
    return [[tuple(b.split('\n')[i:i+2]) for i in range(0,len(b.split('\n')),2)] for b in o.strip().split('\n\n')]
if os.environ.get('BASE'): base=int(os.environ['BASE'],16)
else:
    lo=min(a for a,_ in sam)&~0xffff; probe=[s for s in sam if 'draw::State::' in s[1]][::97][:12]; best=None
    ps=re.compile(r'State::(\w+)')
    for d in range(0,size>>16):
        pass
    hi=max(a for a,_ in sam); cand=[b for b in range(lo,hi-size,-0x10000)] or [lo]
    def score(b):
        r=sym([a-b for a,_ in probe],False); return sum(1 for (a,n),x in zip(probe,r) if ps.search(n) and ps.search(n)[1] in x[0][0])
    for b in cand:
        s=score(b)
        if best is None or s>best[0]: best=(s,b)
        if s>=len(probe)-2: break
    base=best[1]; print('base %x, %d of %d names agree'%(base,best[0],len(probe)),file=sys.stderr)
C=Co.Counter(a-base for a,n in sam if R.search(n)); L=list(C); res=sym(L)
outer=Co.Counter(); inner=Co.Counter(); both=Co.Counter()
nice=lambda p:re.sub(r'.*[\\/](src[\\/]|library[\\/])','',p).replace('\\','/')
def ln(x): m=re.match(r'(.*):(\d+):(\d+)$',x[1]); return (nice(m[1]),int(m[2])) if m else (x[1],0)
for r,x in zip(L,res):
    c=C[r]; o=ln(x[-1]); i=ln(x[0]); outer[o]+=c; inner[(re.sub(r'<.*','',x[0][0])[-60:],)+i]+=c; both[(o,re.sub(r'<.*','',x[max(0,len(x)-2)][0])[-50:] if len(x)>1 else '')]+=c
print('%.2f ms a frame'%(sum(C.values())*u)); src={}
def text(p,n):
    for root in(__import__('os').environ.get('SRC','@WORK@/runners/vodka077v5')+'/crates/larp-gpu/src/',):
        try: s=src.setdefault(p,open(root+p,encoding='utf-8').read().split('\n')); return s[n-1].strip()[:90]
        except Exception: return ''
print('-- by line of the function:'); 
for (o,cal),c in both.most_common(ROW): print('%6.2f %s:%d %-40s %s'%(c*u,o[0],o[1],text(*o),'> '+cal if cal else ''))
print('-- innermost:'); 
for (n,p,l),c in inner.most_common(ROW//2): print('%6.2f %s:%d %s | %s'%(c*u,p,l,n,text(p,l)))
