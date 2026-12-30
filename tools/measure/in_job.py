"""What happens inside one of the title's jobs on its own thread (12/27): of the time from its samples, by the callee right below it, and by the innermost function; and where it sleeps.
usage: in_job.py <pkl> <fps> <function rva hex> [from s] [to s] [rows]"""
import pickle,sys,struct,bisect,re,collections as C
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); fn=int(sys.argv[3],16); A,B=[float(v)*1e6 for v in (sys.argv[4:6] or ('2','15'))]; rows=int(sys.argv[6]) if len(sys.argv)>6 else 22; F,st=D['F'],D['st']; n=(B-A)/1e6*fps
b=open('@WORK@/runners/lmb-bench/occlusion.bin','rb').read(); pe=struct.unpack_from('<I',b,60)[0]; ex,sz=struct.unpack_from('<II',b,pe+24+112+24)
raw=open('@WORK@/GTA6/PrivateBuildV6/cache/images/larp-image-b99f876b74d4a77f.dll','rb').read(); own={}
for i in range(0,sz,12):
    s,e,u=struct.unpack_from('<III',b,ex+i)
    if not e: continue
    k=s
    for _ in range(9):
        x=u&~1
        if not (b[x]>>3)&4: break
        k,_,u=struct.unpack_from('<III',b,x+(b[x+2]+1)//2*4+4)
    own[s]=(e,k)
S=sorted(own)
def f(i):
    q=F[i]
    if not q.startswith('"Unk'): return q.replace('larp-134-v6.exe!','').split('!')[-1][-44:]
    r=int(q.split('0x')[-1],16)-0x7fff96fd0000; j=bisect.bisect_right(S,r)-1; return '%x'%(own[S[j]][1] if j>=0 and r<own[S[j]][0] else r)
N=[f(i) for i in range(len(F))]; me='%x'%fn; per=C.Counter(t for t in ()); below=C.Counter(); inner=C.Counter(); two=C.Counter(); slept=C.Counter(); cnt=C.Counter(); tot=0; run=set((t,x) for t,x in D['sm'])
SK=re.compile(r'^(Rtl|Ki|Ke|Nt|Zw|Ex|Ob|0xffff|0x0000)|ntoskrnl|psynch')
for (t,x),s in st.items():
    if not A<=t<=B: continue
    o=[N[i] for i in s]
    if me not in o: continue
    k=len(o)-1-o[::-1].index(me); up=[z for z in o[:k] if not SK.search(z)][::-1]
    if (t,x) in run: tot+=1; below[up[0] if up else 'itself']+=1; two[' > '.join(up[:3]) or 'itself']+=1; inner[up[-1] if up else 'itself']+=1
    else: slept[' > '.join(up[:4])]+=1
u=1.0/n   # a sample is 1 ms of running (SetProfInt 10000 = 1 ms)
print('runs %.2f ms a frame with it on the stack (%d samples)'%(tot*u,tot))
for h,c in (('right below',below),('three below',two),('innermost',inner)): print(h+':'); [print('  %5.2f  %s'%(v*u,k)) for k,v in c.most_common(rows)]
print('sleeps, times a frame:'); [print('  %5.1f  %s'%(v/n,k)) for k,v in slept.most_common(12)]
