"""Our code by single instruction (12/26): how much of the time sits on few addresses, and the instruction just before each (the one waited for).
usage: cold_loads.py <pack> <fps> <exe with its pdb beside> [rows] [regex of functions]"""
import pickle,re,sys,subprocess,struct,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); exe=sys.argv[3]; ROW=int(sys.argv[4]) if len(sys.argv)>4 else 40; R=re.compile(sys.argv[5]) if len(sys.argv)>5 else None
F,st,cs=D['F'],D['st'],D['cs']; u=1/((max(c[0] for c in cs)-min(c[0] for c in cs))/1e6*fps); B='C:/Program Files/LLVM/bin/'
f=open(exe,'rb').read(); pe=struct.unpack_from('<I',f,60)[0]; pref=struct.unpack_from('<Q',f,pe+48)[0]; size=struct.unpack_from('<I',f,pe+80)[0]
sam=[(int(ip,16),re.sub(r'<.*','',F[st[k][0]].split('!',1)[1])) for k,ip in zip(D['sm'],D['ip']) if st.get(k) and F[st[k][0]].startswith('larp-134')]
def sym(r,inl=True):
    o=subprocess.run([B+'llvm-symbolizer.exe','--obj='+exe,'--demangle','--inlines' if inl else '--no-inlines','--output-style=LLVM'],input='\n'.join(hex(pref+x) for x in r)+'\n',capture_output=True,text=True,encoding='utf-8',errors='replace').stdout
    return [[tuple(b.split('\n')[i:i+2]) for i in range(0,len(b.split('\n')),2)] for b in o.strip().split('\n\n')]
ps=re.compile(r'State::(\w+)'); probe=[s for s in sam if 'draw::State::' in s[1]][::97][:12]; lo=min(a for a,_ in sam)&~0xffff; hi=max(a for a,_ in sam); base=None
for b in list(range(lo,hi-size,-0x10000)) or [lo]:
    if sum(1 for (a,n),x in zip(probe,sym([a-b for a,_ in probe],False)) if ps.search(n) and ps.search(n)[1] in x[0][0])>=len(probe)-2: base=b; break
C=Co.Counter(a-base for a,n in sam if not R or R.search(n)); T=sum(C.values()); m=[c for _,c in C.most_common()]
print('%.1f ms a frame on %d addresses; the first 100: %.0f%%, 500: %.0f%%, 2000: %.0f%%'%(T*u,len(C),*[100*sum(m[:n])/T for n in(100,500,2000)]))
fn={a-base:n for a,n in sam}; top=[a for a,_ in C.most_common(ROW)]; S=sym(top)
for a,x in zip(top,S):
    o=subprocess.run([B+'llvm-objdump.exe','-d','--no-show-raw-insn','--x86-asm-syntax=intel','--start-address='+hex(pref+a-28),'--stop-address='+hex(pref+a+1),exe],capture_output=True,text=True,errors='replace').stdout
    L=[l.split('\t',1)[-1].replace('\t',' ') if '\t' in l else l for l in o.split('\n') if re.match(r'\s*[0-9a-f]+:',l)]
    w=lambda y:'%s:%s'%(re.sub(r'.*[\\/]','',y[1].rsplit(':',2)[0]),y[1].rsplit(':',2)[1]) if y[1].count(':')>=2 else '?'
    print('%5.2f %-34s %-26s %s'%(C[a]*u,fn[a][-34:],' < '.join(w(y) for y in x[:2]),' ; '.join(L[-3:-1])[:110]))
