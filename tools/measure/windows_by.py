"""Windows' share of the game's CPU (12/26), ms a second, by the outermost thing asked of it and by who asked. usage: windows_by.py <pack> [rows]"""
import sys,pickle,re,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); F,st=D['F'],D['st']; R=int(sys.argv[2]) if len(sys.argv)>2 else 40
def cl(f):
    f=f.replace('larp-134-v6.exe!',''); q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return f[-60:]
W=[bool(re.match(r'(ntoskrnl|ntdll|kernelbase|kernel32|hal|win32k|dxgkrnl|dxgmms|wdf|storport|stornvme|ntfs|fltmgr)',f,re.I)) for f in F]; C=[cl(f) for f in F]
a,b=Co.Counter(),Co.Counter(); n=t=0
for k in D['sm']:
    v=st.get(k)
    if not v: continue
    n+=1
    if not W[v[0]]: continue
    t+=1
    i=next((j for j,x in enumerate(v) if not W[x]),len(v))
    kern=[C[x] for x in v[:i]]
    what=' > '.join(reversed([re.sub(r'\.(exe|dll|sys)!',':',x) for x in kern[max(0,len(kern)-4):]]))
    who='title' if i<len(v) and F[v[i]].startswith(('"Unknown"','larp-image')) else (C[v[i]] if i<len(v) else '-')
    a[what]+=1; b[who]+=1
span=(max(c[0] for c in D['cs'])-min(c[0] for c in D['cs']))/1e6; r=len(D['sm'])/max(n,1)/span
print('Windows: %.0f of %.0f ms a second'%(t*r,n*r)); [print('%7.1f  %s'%(c*r,k)) for k,c in b.most_common(R)]; print(); [print('%7.1f  %s'%(c*r,k)) for k,c in a.most_common(R)]
