"""CPU ms per game frame of one process in two `xperf -a dumper -symbols` texts, side by side (12/23): by thread name,
by module (where the sample landed), by function (kernel/ntdll samples go to the first frame above them), and wakes.
usage: py -3.11 -I xperf_frame_cost.py <proc.exe> <dumpA>:<fpsA> <dumpB>:<fpsB>      (samples at 1 kHz)"""
import sys,re,collections,json,os
from concurrent.futures import ProcessPoolExecutor
SYS=('ntoskrnl','ntdll','hal.dll','KernelBase','kernel32','win32u','dxgkrnl','dxgmms2','win32k')
def one(a):
    path,proc=a; C=collections.Counter
    names={}; cpu=C(); mod=C(); fun=C(); ker=C(); kfun=C(); wake=C(); wakesrc=C(); thrfun=collections.defaultdict(C); n=0; t0=t1=None; cur=None; st=[]; tag=proc+' ('
    def flush():
        if cur is None: return
        fr=[f if '!0x' not in f else f.split('!')[0]+'!?' for f in st] or ['(no stack)!?']
        m=fr[0].split('!')[0]; mod[m]+=1
        u=next((f for f in fr if not f.startswith(SYS)),fr[0]); fun[u]+=1; thrfun[cur][u]+=1
        if fr[0].startswith(SYS): ker[u]+=1; kfun[fr[0]]+=1
    with open(path,encoding='utf-8',errors='replace') as fh:
        for line in fh:
            s=line.lstrip()
            if s.startswith('Stack,'):
                if cur is not None:
                    p=s.split(',',5)
                    if len(p)==6: st.append(p[5].strip())
                continue
            flush(); cur=None; st=[]
            if s.startswith('SampledProfile,'):
                p=[x.strip() for x in s.split(',')]
                if tag in p[2].lower() and p[3].isdigit():
                    cur=int(p[3]); cpu[cur]+=1; n+=1; t=int(p[1]); t0=t0 or t; t1=t
            elif s.startswith('ReadyThread,'):
                p=[x.strip() for x in s.split(',')]
                if len(p)>5 and tag in p[4].lower() and p[5].isdigit(): wake[int(p[5])]+=1
            elif s.startswith(('T-DCStart,','T-Start,')) and tag in s.lower():
                p=[x.strip() for x in s.split(',')]
                if p[3].isdigit(): names[int(p[3])]=p[-1].strip('"')
        flush()
    secs=(t1-t0)/1e6
    g=lambda t:re.sub(r'[\s_#:-]*\d+$','',names.get(t,'?')) or '?'
    th=C(); tw=C(); tf=collections.defaultdict(C)
    for t,c in cpu.items(): th[g(t)]+=c; tf[g(t)].update(thrfun[t])
    for t,c in wake.items(): tw[g(t)]+=c
    return dict(n=n,secs=secs,thr=th,wake=tw,mod=mod,fun=fun,ker=ker,kfun=kfun,tf={k:v for k,v in tf.items()})
if __name__=='__main__':
    proc=sys.argv[1].lower(); ps=[x.rsplit(':',1) for x in sys.argv[2:4]]
    with ProcessPoolExecutor(2) as ex: A,B=ex.map(one,[(p,proc) for p,_ in ps])
    fa,fb=(d['secs']*float(f) for d,(_,f) in zip((A,B),ps))
    print('A %.1f s, %.1f cores, %.1f CPU ms/frame | B %.1f s, %.1f cores, %.1f CPU ms/frame'%(A['secs'],A['n']/A['secs']/1e3,A['n']/fa,B['secs'],B['n']/B['secs']/1e3,B['n']/fb))
    def tab(title,k,top,unit='CPU ms/frame',by='size'):
        a,b=A[k],B[k]; keys=set(a)|set(b); v={x:(a[x]/fa,b[x]/fb) for x in keys}
        o=sorted(keys,key=lambda x:-(max(v[x]) if by=='size' else v[x][0]-v[x][1]))[:top]
        print('\n%s (%s: A, B, A-B)'%(title,unit))
        for x in o: print('%7.2f %7.2f %+7.2f  %s'%(v[x][0],v[x][1],v[x][0]-v[x][1],x[:120]))
    tab('threads','thr',30); tab('wakes','wake',16,'per frame'); tab('modules','mod',18); tab('functions','fun',60); tab('where A costs more than B','fun',30,by='diff')
    tab('kernel and ntdll time, by who called','ker',25); tab('kernel functions','kfun',25)
    for g,_ in A['thr'].most_common(8):
        print('\n[%s] top functions, A ms/frame: '%g+'; '.join('%s %.2f'%(f[:70],c/fa) for f,c in A['tf'][g].most_common(8)))
