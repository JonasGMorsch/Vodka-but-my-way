import csv,json,os,statistics as S,time
W='@WORK@/GTA6/PrivateBuildV8/cache/loop-fly/'
runs=sorted(os.listdir(W+'work/runs'))
def run_of(name):
    want='ticks\\\\'+name+'.csv'
    for r in reversed(runs):
        p=W+'work/runs/'+r+'/run.json'
        if os.path.exists(p) and (want in open(p,encoding='utf-8',errors='replace').read()): return r
    m=os.path.getmtime(W+'ticks/'+name+'.csv'); return min(runs,key=lambda r:abs(os.path.getmtime(W+'work/runs/'+r)-m))
q=lambda v,p:sorted(v)[min(len(v)-1,int(p*len(v)))]
for name in('free','even'):
    r=run_of(name); R=W+'work/runs/'+r+'/'
    T=[tuple(int(x)/1e4 for x in l.split(',')) for l in open(W+'ticks/'+name+'.csv') if l.count(',')==1 and l.strip()[-1].isdigit()]
    ev=[json.loads(l) for l in open(R+'scenario.jsonl') if l.strip()]; f0=min(e['qpc_ticks'] for e in ev if e['name']=='flight')/1e4; f1=max(e['qpc_ticks'] for e in ev)/1e4
    rows=[(b[1]-f0,b[0]-a[0],b[1]-a[1]) for a,b in zip(T,T[1:]) if f0<=b[1]<=f1]
    if not rows: print(name,r,'no rows',len(T)); continue
    err=[abs(t-s) for _,t,s in rows]
    print('==',name,r,len(rows),'frames | time between pictures: middle %.1f, spread %.1f | between game steps: middle %.1f, spread %.1f'%(S.median(x[2] for x in rows),S.pstdev([x[2] for x in rows]),S.median(x[1] for x in rows),S.pstdev([x[1] for x in rows])))
    print('   step against picture, off by: middle %.1f ms, one in ten over %.1f, one in a hundred over %.1f, most %.1f'%(S.median(err),q(err,.9),q(err,.99),max(err)))
    # nine places of 5.5 s each: by the time since the jump
    for a,b in((0,.5),(.5,1),(1,2),(2,3),(3,4),(4,5.5)):
        z=[x for x in rows if a<=(x[0]/1000)%5.5<b]
        if z: e=[abs(t-s) for _,t,s in z]; print('   %.1f to %.1f s behind a jump: steps %4.1f..%4.1f ms (5%%..95%%), pictures %4.1f..%4.1f, off by %.1f in the middle, 1 in 10 over %.1f'%(a,b,q([x[1] for x in z],.05),q([x[1] for x in z],.95),q([x[2] for x in z],.05),q([x[2] for x in z],.95),S.median(e),q(e,.9)))
    i=max(range(len(rows)),key=lambda i:abs(rows[i][1]-rows[i][2])); print('   worst at %.1f s, step/picture:'%(rows[i][0]/1000),' '.join('%.0f/%.0f'%(t,s) for _,t,s in rows[max(0,i-5):i+9]))
