"""Whole-drive CPU of the game from the start/end counters (12/26): cores busy, share of 36 threads, ms a real frame, busiest thread. usage: cpu_drive.py <tag>"""
import csv,glob,re,sys
B='@WORK@/GTA6/PrivateBuildV6/logs/'
for p in sorted(glob.glob(B+'cpu-%s-*.csv'%sys.argv[1]),key=lambda p:int(re.search(r'-(\d+)-\w+\.csv',p)[1])):
    L=[l.strip() for l in open(p,encoding='utf-8-sig')]; h=L[0].split(',')
    n=[l.split(',') for l in L[1:] if l and not l.startswith('#')]
    if len(n)<2: print(p[-20:],'one reading only'); continue
    a,b=[dict(zip(h,map(float,x[:len(h)]))) for x in (n[0],n[-1])]; s=(b['qpc']-a['qpc'])/1e7; c=(b['game_cpu_100ns']-a['game_cpu_100ns'])/1e7
    f=0
    m=p.replace('cpu-','pm-')
    try:
        q0,q1=a['qpc'],b['qpc']; f=sum(1 for r in csv.DictReader(open(m,encoding='utf-8-sig')) if q0<=float(r['TimeInQPC'])<=q1)/2
    except Exception as e: pass
    pc=(b['pc_busy_100ns']-a['pc_busy_100ns'])/(b['pc_total_100ns']-a['pc_total_100ns'])*100
    print('%-22s %5.1f s  game %.1f cores  %.0f ms a real frame (%.1f fps)  whole PC %.0f%%'%(re.sub(r'.*cpu-|\.csv','',p),s,c/s,1000*c/f if f else 0,f/s,pc))
