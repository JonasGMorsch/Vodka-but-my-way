"""All packets of one GPU queue in a time window, one line per packet with submit/run/done (12/23).
usage: py -3.11 -I gpuq_window.py <dump> <from us> <to us> <ctx suffix>[,ctx...]   (times relative to <from>)"""
import sys,re
f,a,b,cs=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]),sys.argv[4].split(',')
K={0:'render',4:'WAIT',5:'signal',7:'present'}
S={}; 
for l in open(f,encoding='utf-8',errors='replace'):
    if 'DxgKrnl/QueuePacket/' not in l[:50] : continue
    p=[x.strip() for x in l.split(',')]
    if not p[1].isdigit(): continue
    t=int(p[1]); c=next((x for x in cs if p[9].endswith(x)),None)
    if not c or not a-60000<=t<=b+60000: continue
    if 'Start' in p[0]:
        x=p[10:]
        if x[0]=='0' and len(x)>6 and '[' not in l[90:]: seq=int(x[1]); ty='render'; ob=''
        elif x[0]=='7' and len(x)>6: seq=int(x[1]); ty='present'; ob=''
        elif '[' in ''.join(x): seq=int(x[0]); ty='signal'; ob=x[3].strip('[]')[-4:]+'='+x[4].strip('[]')
        else: seq=int(x[0]); ty='WAIT'; ob=x[2][-4:]+'>='+x[3]
        S[(c,seq)]=[t,None,None,ty,ob,int(p[3])]
    else:
        q=S.get((c,int(p[11])))
        if q: 
            i=1 if 'Info' in p[0] else 2
            q[i]=t if q[i] is None or i==2 else q[i]
r=lambda t:'   --  ' if t is None else '%+7.2f'%((t-a)/1e3)
for (c,s),(t,u,d,ty,ob,th) in sorted(S.items(),key=lambda k:(k[0][0],k[0][1])):
    if (d or 1e18)>=a and t<=b: print(c[-4:],s,'sub',r(t),'run',r(u),'done',r(d),ty,ob,'thr',th)
