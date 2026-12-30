"""What each wake of the game's threads was worth. Reads `xperf -a dumper -symbols` text on stdin (streaming).
A slice = switched in after a WAIT until switched out. Per thread kind and per wait site (first frames outside Windows):
wakes per frame, how many slices under 5/20/50 us, and the CPU they used.   (written 12/23)
usage: xperf -i x.etl -symbols -a dumper | py -3.11 -I wake_worth.py <proc.exe> <fps>"""
import sys,collections,re
proc,fps=sys.argv[1]+' (',float(sys.argv[2])
SYS=('ntoskrnl','ntdll','KernelBase','kernel32','win32u','hal','ntkrnlmp')
pend=set(); names={}; on={}; sl=[]; site={}; t0=t1=None; key=None; fr=[]; hdr=None; ready=collections.Counter()
def close():
    global key,fr
    if key is not None and fr:
        u=[f for f in fr if not f.startswith(SYS)][:3]
        u=[(f.split('!')[0]+'!'+re.sub(r'<.*','',f.split('!',1)[-1])) if '!0x' not in f else f.split('+')[0] for f in u]
        site[key]=' < '.join(x.replace('larp-134-v6.exe!','').replace('larp-image-b99f876b74d4a77f.dll!','T!')[-70:] for x in u)
    key=None; fr=[]
for l in sys.stdin:
    s=l.lstrip()
    if s.startswith('Stack,'):
        p=s.split(',',5)
        if len(p)==6:
            k=(p[1].strip(),p[2].strip())
            if k!=key:
                close(); key=k if k in pend else None
            if key: fr.append(p[5].strip())
        continue
    if s.startswith('CSwitch,'):
        p=[x.strip() for x in s.split(',')]
        if not p[1].isdigit(): hdr=p; continue
        t=int(p[1]); t0=t0 or t; t1=t
        old=p[9]
        if old in on:
            a,w,cs=on.pop(old); sl.append((old,a,t-a,w,cs))
        if proc in p[2]:
            on[p[3]]=(t,int(p[6]) if p[6].isdigit() else 0,p[20] if len(p)>20 else '')
            pend.add((p[1],p[3]))
    elif s.startswith(('T-DCStart,','T-Start,','T-DCEnd,')) and proc in s:
        p=[x.strip() for x in s.split(',')]
        if p[3].isdigit(): names[p[3]]=p[-1].strip('"')
close()
f=(t1-t0)/1e6*fps; g=lambda t:re.sub(r'[\s_#:-]*\d+$','',names.get(t,'?')) or '?'
print('header:',hdr); print('%.1f s, %.0f frames'%((t1-t0)/1e6,f))
def table(title,keyf,rows):
    D=collections.defaultdict(list)
    for x in sl: D[keyf(x)].append(x[2])
    print('\n%s\n%9s %7s %7s %7s %9s %9s'%(title,'wakes/fr','<5us','<20us','<50us','CPU ms/fr','in <20us'))
    for k,v in sorted(D.items(),key=lambda x:-len(x[1]))[:rows]:
        n=len(v); print('%9.1f %6.0f%% %6.0f%% %6.0f%% %9.2f %9.2f  %s'%(n/f,*(100*sum(y<c for y in v)/n for c in (5,20,50)),sum(v)/1e3/f,sum(y for y in v if y<20)/1e3/f,k))
table('by thread kind',lambda x:g(x[0]),22)
table('by thread (busiest wakers)',lambda x:x[0]+' '+names.get(x[0],'?'),45)
table('by wait site',lambda x:g(x[0])[:12]+' | '+site.get((str(x[1]),x[0]),'?'),60)
W=collections.defaultdict(list)
for x in sl:
    k=site.get((str(x[1]),x[0]),'?')
    if 'contended' in k or 'park' in k or 'Condvar' in k or 'wait' in k or 'join' in k or 'turn' in k: W[g(x[0])[:12]+' | '+k].append(x[3])
print('\ntime blocked, by lock or wait site (summed over threads)\n%9s %9s %8s %8s'%('ms/frame','waits/fr','p50 us','p95 us'))
for k,v in sorted(W.items(),key=lambda x:-sum(x[1]))[:70]:
    v.sort(); print('%9.2f %9.1f %8d %8d  %s'%(sum(v)/1e3/f,len(v)/f,v[len(v)//2],v[int(len(v)*.95)],k))
c=collections.Counter(x[4] for x in sl); print('\nCPU idle state it came from:',c.most_common(6))
