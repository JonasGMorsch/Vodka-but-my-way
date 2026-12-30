"""12/28: frames of a run over a route of hard scene changes (work/scenes.toml, 5.5 s a place): what each change costs. usage: jumps.py <run folder> [seconds a place]"""
import sys,csv,collections
R=sys.argv[1]; H=float(sys.argv[2]) if len(sys.argv)>2 else 5.5; P=collections.defaultdict(list)
for r in csv.DictReader(open(R+'/frames.csv')):
    if r['phase'] in ('flight','quarter','half','three_quarters') and r['frametime_ms']: P[int(r['pass'])].append((float(r['elapsed_seconds']),float(r['frametime_ms'])))
for p,F in P.items():
    t0=F[0][0]; 
    # generated pictures come in between: a real frame is a pair
    print('pass',p,len(F),'pictures, %.0f s'%(F[-1][0]-t0),'over 50 ms:',sum(f>50 for _,f in F),'over 100:',sum(f>100 for _,f in F),'over 200:',sum(f>200 for _,f in F),'longest %.0f'%max(f for _,f in F),'| ms in frames over 50: %.0f'%sum(f for _,f in F if f>50))
    for k in range(int((F[-1][0]-t0)/H)+1):
        q=[(t-t0-k*H,f) for t,f in F if k*H<=t-t0<(k+1)*H]
        if q: print('   place %d: '%(k+1)+'  '.join('%.0f ms at %.1f s'%(f,t) for t,f in q if f>60)[:230])
