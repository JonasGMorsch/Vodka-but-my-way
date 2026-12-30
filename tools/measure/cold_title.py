"""The title's hottest single instructions, those waiting on a line shared with other threads first (12/26). usage: cold_title.py <image> <pack> <fps> [rows]"""
import pickle,re,sys,struct,bisect,subprocess,collections as Co
f=open(sys.argv[1],'rb').read(); D=pickle.load(open(sys.argv[2],'rb')); fps=float(sys.argv[3]); ROW=int(sys.argv[4]) if len(sys.argv)>4 else 40
pe=struct.unpack_from('<I',f,60)[0]; ns=struct.unpack_from('<H',f,pe+6)[0]; oh=struct.unpack_from('<H',f,pe+20)[0]; pref=struct.unpack_from('<Q',f,pe+48)[0]
sec=[struct.unpack_from('<IIII',f,pe+24+oh+40*i+8) for i in range(ns)]; off=lambda r: next(ro+r-va for vs,va,rs,ro in sec if va<=r<va+max(vs,rs))
xr,xs=struct.unpack_from('<II',f,pe+24+112+24); o=off(xr); fs=sorted(struct.unpack_from('<II',f,o+12*i) for i in range(xs//12)); st=[a for a,_ in fs]; BASE=__import__('sys').path.insert(0,'@WORK@/victory-cache/scripts') or __import__('titlebase').base()
cs=D['cs']; u=1/((max(c[0] for c in cs)-min(c[0] for c in cs))/1e6*fps); C=Co.Counter(); T=Co.defaultdict(set)
for k,ip in zip(D['sm'],D['ip']):
    r=int(ip,16)-BASE
    if 0<=r<0xc000000: C[r]+=1; T[r].add(k[1])
print('%.1f ms a frame'%(sum(C.values())*u)); B='C:/Program Files/LLVM/bin/llvm-objdump.exe'; cache={}; L=[]
def body(g):
    if g not in cache:
        i=bisect.bisect_right(st,g)-1; t=subprocess.run([B,'-d','--no-show-raw-insn','--x86-asm-syntax=intel','--start-address='+hex(pref+fs[i][0]),'--stop-address='+hex(pref+fs[i][1]),sys.argv[1]],capture_output=True,text=True,errors='replace').stdout
        cache[g]=[(int(m[1],16)-pref,re.sub(r'<.*?>','',m[2].replace('\t',' ')).strip()) for m in re.finditer(r'^\s*([0-9a-f]+):\s*(.*)$',t,re.M)]
    return cache[g]
LK=0; tot=Co.Counter()
for a,c in C.most_common(700):
    g=st[bisect.bisect_right(st,a)-1]; b=body(g); j=next((i for i,x in enumerate(b) if x[0]==a),None)
    if j is None: continue
    before=[x[1] for x in b[max(0,j-3):j]]; lock='lock' in ' '.join(before[-2:]) or 'xchg' in ' '.join(before[-1:]); L.append((c,a,g,before,lock,len(T[a]))); 
    if lock: LK+=c
print('behind a locked instruction, of the first 700 addresses: %.1f ms'%(LK*u)); print('--- locked')
for c,a,g,b,l,n in [x for x in L if x[4]][:ROW]: print('%5.2f %7x in %7x  %2d threads  %s'%(c*u,a,g,n,' ; '.join(b[-2:])[:110]))
print('--- the rest')
for c,a,g,b,l,n in [x for x in L if not x[4]][:ROW]: print('%5.2f %7x in %7x  %2d threads  %s'%(c*u,a,g,n,' ; '.join(b[-2:])[:110]))
