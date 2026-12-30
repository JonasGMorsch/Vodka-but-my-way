"""What the present queue waits for before each flip (12/23). GPU trace text from ab_interleave.ps1 -GpuTrace.
usage: py -3.11 -I gpuq_flips.py <dump.txt> [how many pairs of each kind to print=2]"""
import sys,re,collections
P='Microsoft-Windows-DxgKrnl/'
show=int(sys.argv[2]) if len(sys.argv)>2 else 2
ev=[]; names={}
for l in open(sys.argv[1],encoding='utf-8',errors='replace'):
    l=l.strip()
    if l.startswith(('T-Start','T-DCStart')):
        p=[x.strip() for x in l.split(',')]
        try: names[int(p[3])]=p[-1].strip('" ')
        except Exception: pass
    if not l.startswith(P): continue
    p=[x.strip() for x in l.split(',')]
    if not p[1].isdigit(): continue
    ev.append((int(p[1]),p[0][len(P):],p[2],int(p[3]),p[9:]))
ev.sort(key=lambda e:e[0])
pres=[e for e in ev if e[1]=='PresentQueuePacket/win:Start' and 'larp' in e[2]]
ctx=collections.Counter(e[4][0] for e in pres).most_common(1)[0][0]
print('present queue',ctx,len(pres),'presents, by thread',collections.Counter('%d %s'%(e[3],names.get(e[3],'?')) for e in pres))
stop={e[4][0]:e[0] for e in ev if e[1]=='PresentQueuePacket/win:Stop'}
T=[(e[0],stop.get(e[4][2]),e[4][2],e[3]) for e in pres]; T=[t for t in T if t[1]]
q=[e for e in ev if (e[1].startswith('QueuePacket/') and e[4][0]==ctx) or (e[1].startswith('WaitForSynchronizationObjectFromGpu') and e[4][0]==ctx) or (e[1].startswith('UnwaitQueuePacket') and e[4][1]==ctx) or (e[1].startswith('PresentQueuePacket'))]
pairs=[(a,b) for a,b in zip(T,T[1:]) if b[0]-a[0]<4500 and b[1]-a[1]>5000]
g=sorted(b[1]-a[1] for a,b in pairs); m=g[len(g)//2]; print(len(pairs),'pairs; done gap median %.1f ms, p90 %.1f'%(m/1e3,g[int(len(g)*.9)]/1e3))
late=[p for p in pairs if p[1][1]-p[0][1]>1.4*m]; ok=[p for p in pairs if abs(p[1][1]-p[0][1]-m)<1500]
KIND={'0':'render','1':'signal?','4':'wait','5':'signal','7':'present'}
for name,ps in (('LATE',late),('ON TIME',ok)):
    print('=====',name,len(ps))
    for a,b in ps[len(ps)//3:len(ps)//3+show]:
        print('--- generated sent %d, real sent +%.2f, real done +%.2f'%(a[0],(b[0]-a[0])/1e3,(b[1]-a[0])/1e3))
        for e in q:
            if a[0]-600<=e[0]<=b[1]+300:
                k=e[1].replace('/win:Start',' SUBMIT').replace('/win:Info',' run').replace('/win:Stop',' done')
                x=e[4][1:3] if 'Queue' in k else e[4][1:]
                if k.startswith('QueuePacket'): x=[KIND.get(e[4][1],e[4][1]) if len(e[4])<8 or 'done' in k else ''] + e[4][1:8]
                print('  %+7.2f ms %-34s %-22s %s'%((e[0]-a[0])/1e3,k,names.get(e[3],e[2])[:22],' '.join(x)[:110]))
