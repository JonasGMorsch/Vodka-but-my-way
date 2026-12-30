"""Which kinds of needless waits hold the time. Rules: A = only 'Nothing' with nothing but Home>Written (first uses); B = A and 'Nothing' of any layouts; C = all kinds. In order."""
import sys
exec(open('batches.py').read().split("A=C.Counter(); top=[]")[0].split('"""',2)[2])
def rule(which):
    tot=C.Counter(); by=C.Counter()
    for r in runs:
        now=new=0;m=m2=0;W=set();R=set();first=True
        for k in r:
            kr=set(keys(cmds[k][2]));kw=set(keys(cmds[k][3])); c=cost(cmds[k][1]); w=re.findall(r' WAIT (\w+) \[(.*?)\]',raw[k])
            if w:
                now+=m;m=0
                tied=first or W&(kr|kw) or R&kw or not(kr or kw)
                g={x for x,_ in w}; lay={y for _,z in w for y in z.split()}
                may={'A':g=={'Nothing'} and lay<={'Home>Written'},'B':g=={'Nothing'},'C':True,'D':g<={'Nothing','Programs'},'P':g=={'Programs'}and lay<={'Home>Written'}}[which]
                if tied or not may:
                    new+=m2;m2=0;W=set();R=set();first=False
                    if may and tied: tot['tied']+=1
                else: tot['gone']+=1; by[cmds[k][1]]+=1
            W|=kw;R|=kr;m=max(m,c);m2=max(m2,c)
        tot['ms']+=now+m-new-m2
    return tot,by
for x in 'ABDCP':
    t,b=rule(x); print(x,'gone',t['gone'],'tied',t['tied'],'ms less %.2f'%t['ms'],b.most_common(9))
