"""First and second counter by thread group, and their ratio, from bin\\pmc_at_flight.ps1 (12/23).
usage: py -3.11 -I pmc_threads.py <xperf dumper text> [process=larp-134-v6.exe]
Each Pmc event comes with the thread switch of the same time and holds that processor's running counts."""
import sys,re,collections as C
want=sys.argv[2] if len(sys.argv)>2 else 'larp-134-v6.exe'
by=C.defaultdict(lambda:[0,0]); names={}; last={}; held=None; t0=t1=None
for line in open(sys.argv[1],errors='replace'):
    s=line.lstrip()
    if s.startswith('Pmc,'):
        p=[x.strip() for x in s.split(',')]
        try: held=(int(p[1]),[int(v) for v in p[3:5]])
        except (ValueError,IndexError): held=None
    elif s.startswith(('T-DCStart,','T-Start,')):
        p=[x.strip() for x in s.split(',')]
        try: names[int(p[3])]=re.sub(r'-?\d+$','',p[-1].strip('"'))
        except (ValueError,IndexError): pass
    elif s.startswith('CSwitch,'):
        p=[x.strip() for x in s.split(',')]
        try: ts=int(p[1]); old=p[8]; tid=int(p[9]); cpu=int(p[16])
        except (ValueError,IndexError): continue
        t0=ts if t0 is None else t0; t1=ts
        if held and held[0]==ts and len(held[1])==2:
            if cpu in last:
                d=[(a-b)&0xffffffffffff for a,b in zip(held[1],last[cpu])]
                if max(d)<1<<36:
                    k=(old,tid); by[k]=[a+b for a,b in zip(by[k],d)]
            last[cpu]=held[1]
        held=None
S=(t1-t0)/1e6; g=C.defaultdict(lambda:[0,0]); n=C.Counter()
for (pr,tid),v in by.items():
    k=names.get(tid,'?') if want in pr else ('(idle)' if tid==0 else '(other programs)')
    if want in pr and k in('Unknown','','?'): k='game threads'
    g[k]=[a+b for a,b in zip(g[k],v)]; n[k]+=1
tot=[sum(v[i] for k,v in g.items() if not k.startswith('(')) for i in range(2)]; g['ALL of the game']=tot
print('%.1f s'%S); print('%-26s %4s %12s %12s %10s %12s'%('threads','n','first G/s','second G/s','1st/2nd','2nd per 1000'))
for k,v in sorted(g.items(),key=lambda x:-x[1][0])[:24]:
    print('%-26s %4d %12.3f %12.3f %10.2f %12.2f'%(k[:26],n[k],v[0]/S/1e9,v[1]/S/1e9,v[0]/max(v[1],1),1e3*v[1]/max(v[0],1)))
