"""The title's own code and the kernel's part in a window, ms a real frame (12/26). usage: cost_title.py <pack.pkl> <A s> <B s> <fps> [rows]
Title addresses are booked by blocks of 256 bytes at the top, and the kernel by its own top function with the caller outside of the kernel."""
import sys,pickle,re,collections as C
D=pickle.load(open(sys.argv[1],'rb')); A,B,fps=float(sys.argv[2])*1e6,float(sys.argv[3])*1e6,float(sys.argv[4]); rows=int(sys.argv[5]) if len(sys.argv)>5 else 40
F,st,ip=D['F'],D['st'],D['ip']; n=(B-A)/1e6*fps
T=[f.startswith('"Unknown"') for f in F]; K=[f.split('!')[0] in('ntoskrnl.exe','win32kfull.sys','dxgkrnl.sys','dxgmms2.sys','FLTMGR.SYS','Ntfs.sys','amdkmdag.sys','ntkrnlmp.exe') or f.split('!')[0].lower().endswith('.sys') for f in F]
adr=lambda f:int(f.split('0x')[-1],16) if '0x' in f else 0
t,k,kt,tt=C.Counter(),C.Counter(),C.Counter(),C.Counter(); names=D['names']
for s in D['sm']:
    if not A<=s[0]<B: continue
    x=st.get(s)
    if not x: continue
    tt[str(names.get(s[1],'?'))[:24]]+=1
    if T[x[0]]: t[adr(F[x[0]])>>8<<8]+=1
    elif K[x[0]]:
        out=next((F[y] for y in x if not K[y]),'-'); kt[F[x[0]].split('!')[-1][:46]]+=1
        out2=next((F[y] for y in x if not K[y] and not re.match(r'(ntdll|KernelBase|kernel32)',F[y])),'-')
        k[(re.sub('0x0000','',out.split('!')[-1])[:40],re.sub('larp-134-v6.exe!','',out2)[-60:])]+=1
print('image base unknown; hottest title blocks:'); print('  '.join(f'{a:x}:{c/n:.2f}' for a,c in t.most_common(60))); 
tot=sum(t.values()); acc=0
for i,(a,c) in enumerate(t.most_common()):
    acc+=c
    if i in(9,49,199,999): print(f'the {i+1} hottest blocks hold {100*acc/tot:.0f}% of {tot/n:.0f} ms')
print('\nkernel by function'); print('  '.join(f'{f} {c/n:.2f}' for f,c in kt.most_common(30)))
print('\nkernel by caller'); [print(f'{c/n:6.2f}  {a}  < {b}') for (a,b),c in k.most_common(rows)]
