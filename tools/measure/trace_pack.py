"""Packs an `xperf -symbols -a dumper` text (stdin) into a small pickle for critical_path.py: switches, readies, samples with
the first 6 frames, thread names. (12/23)   usage: xperf -i x.etl -symbols -a dumper | py -3.11 -I trace_pack.py <proc.exe> <out.pkl>"""
import sys,pickle
proc=sys.argv[1]+' ('; I={}; F=[]
def fid(s):
    i=I.get(s)
    if i is None: i=I[s]=len(F); F.append(s)
    return i
import re
SKIP=re.compile(r'!(KeExpandKernelStack|Etwp|EtwTrace|SwapContext|KiSwap|KiCommitThreadWait|KiSystemServiceCopyEnd|KiSystemServiceExit)')
ip=[]; names={}; owner={}; cs=[]; rd=[]; sm=[]; st={}; cur=None; key=None; fr=None
for l in sys.stdin:
    s=l.lstrip()
    if s.startswith('Stack,'):
        p=s.split(',',5)
        if len(p)<6: continue
        k=(p[1].strip(),p[2].strip())
        if k!=key: key=k; fr=st.get(k)
        if fr is not None and SKIP.search(p[5]): continue   # the tracer's own frames and the switch itself (12/25)
        if fr is not None and len(fr)<26: fr.append(fid(p[5].strip().split('+0x')[0] if '!0x' not in p[5] else p[5].strip()))
        continue
    if s.startswith('CSwitch,'):
        p=[x.strip() for x in s.split(',')]
        if not p[1].isdigit(): continue
        g=proc in p[2]; cs.append((int(p[1]),int(p[3]) if p[3].isdigit() else 0,int(p[9]) if p[9].isdigit() else 0,int(p[16]) if len(p)>16 and p[16].isdigit() else -1,p[12]))
        if g: st[(p[1],p[3])]=[]
    elif s.startswith('ReadyThread,'):
        p=[x.strip() for x in s.split(',')]
        if len(p)>5 and p[1].isdigit() and p[5].isdigit() and proc in p[4]: rd.append((int(p[1]),int(p[3]) if p[3].isdigit() else 0,int(p[5]),proc in p[2]))
    elif s.startswith('SampledProfile,'):
        p=[x.strip() for x in s.split(',')]
        if proc in p[2]: sm.append((int(p[1]),int(p[3]))); ip.append(p[4]); st[(p[1],p[3])]=[]
    elif s.startswith(('T-DCStart,','T-Start,','T-DCEnd,')) and proc in s:
        p=[x.strip() for x in s.split(',')]
        if p[3].isdigit(): names[int(p[3])]=p[-1].strip('"')
S={(int(a),int(b)):tuple(v) for (a,b),v in st.items() if v}
D=dict(ip=ip,names=names,cs=cs,rd=rd,sm=sm,st=S,F=F)
if sys.argv[2]=='-': pickle.dump(D,sys.stdout.buffer,protocol=4); sys.exit()   # to trace_pack_fast.py, in memory
pickle.dump(D,open(sys.argv[2],'wb'),protocol=4)
print(len(cs),'switches',len(rd),'readies',len(sm),'samples',len(S),'stacks',len(F),'functions')
