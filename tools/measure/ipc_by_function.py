"""12/27: instructions per cycle and RAM misses of every function, the title's and ours, from pmc_sample.ps1's trace.
usage: ipc_by_function.py <trace.etl> <fps> [rows=45] [exe=larp-134-v6.exe]     (symbols of ours: _NT_SYMBOL_PATH as for trace_pack_fast.py)
'lost' = cycles above what the function would take at 1.5 instructions a cycle, in ms of a frame at 2.3 GHz: that is the list to work down."""
import sys,re,subprocess,struct,bisect,collections as C,titlebase,pickle,os
X='C:/Program Files (x86)/Windows Kits/10/Windows Performance Toolkit/xperf.exe'; etl=sys.argv[1]; fps=float(sys.argv[2]); rows=int(sys.argv[3]) if len(sys.argv)>3 else 45; exe=sys.argv[4] if len(sys.argv)>4 else 'larp-134-v6.exe'
PER={'InstructionRetired':1000003,'TotalCycles':1000003,'LLCMisses':20011}
b=open('@WORK@/GTA6/PrivateBuildV6/cache/images/larp-image-b99f876b74d4a77f.dll','rb').read(); u32=lambda o:struct.unpack_from('<I',b,o)[0]; pe=u32(60); n=struct.unpack_from('<H',b,pe+6)[0]; o=struct.unpack_from('<H',b,pe+20)[0]
S=[struct.unpack_from('<IIII',b,pe+24+o+40*i+8) for i in range(n)]; ex,sz=u32(pe+24+112+24),u32(pe+24+112+28); at=lambda r:next(p+r-v for vs,v,rs,p in S if v<=r<v+max(vs,rs)); q=at(ex); own={}
for i in range(0,sz,12):
    s,e,u=struct.unpack_from('<III',b,q+i)
    if not e: continue
    k=s
    for _ in range(9):
        x=at(u&~1)
        if not (b[x]>>3)&4: break
        k,_,u=struct.unpack_from('<III',b,x+(b[x+2]+1)//2*4+4)
    own[s]=k
start=sorted(own); base=titlebase.base(); end=base+0x7800000
A=C.defaultdict(C.Counter); M=C.defaultdict(C.Counter); hot=C.defaultdict(C.Counter); t0=t1=None
p=subprocess.Popen([X,'-i',etl,'-symbols','-a','dumper'],stdout=subprocess.PIPE,text=True,errors='replace')
for l in p.stdout:
    if 'PmcInterrupt,' not in l[:28] or exe not in l: continue
    f=[x.strip() for x in l.split(',')]; k=PER.get(f[-2])
    if not k: continue
    t=int(f[1]); t0=t if t0 is None else t0; t1=t; ip=int(f[4],16)
    if base<=ip<end: r=ip-base; j=bisect.bisect_right(start,r)-1; name='title %x'%own[start[j]]; hot[name][r]+=f[-2]=='TotalCycles'; mod='the title'
    else:
        name=re.sub(r'<[^<>]*>','',','.join(f[6:-2])).replace(exe+'!','')[-78:]; mod=name.split('!')[0] if '!' in name else 'ours'
    A[name][f[-2]]+=k; M[mod][f[-2]]+=k; M['ALL'][f[-2]]+=k
span=(t1-t0)/1e6; fr=span*fps; ms=lambda c:c/2.3e9*1000/fr
def line(name,c): i,y,m=c['InstructionRetired'],c['TotalCycles'],c['LLCMisses']; return '%7.2f ms  %4.2f a cycle  %5.1f misses per 1000  lost %6.2f  %s'%(ms(y),i/y if y else 0,1000*m/i if i else 0,ms(y-i/1.5),name)
print('%.1f s, %d frames'%(span,fr)); print('\n'.join(line(k,c) for k,c in sorted(M.items(),key=lambda x:-x[1]['TotalCycles'])[:14])); print()
for k,c in sorted(A.items(),key=lambda x:-(x[1]['TotalCycles']-x[1]['InstructionRetired']/1.5))[:rows]:
    print(line(k,c),' at '+' '.join('%x:%d%%'%(r,100*v/max(1,sum(hot[k].values()))) for r,v in hot[k].most_common(4)) if k in hot else '')
pickle.dump(dict(A={k:dict(v) for k,v in A.items()},hot={k:dict(v) for k,v in hot.items()},frames=fr),open(os.path.splitext(etl)[0]+'-ipc.pkl','wb'))
