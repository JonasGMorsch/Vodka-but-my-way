"""The skip at the start of the drive: every run's real frames over a limit in the first seconds after the camera begins to move.
usage: start_skip.py <seconds> <limit ms> <run> [run...]   (0 s = the flight begins)"""
import csv,json,sys
from collections import Counter
B='@WORK@/GTA6/PrivateBuildV6/benchmarks/'
S,L=float(sys.argv[1]),float(sys.argv[2])
for run in sys.argv[3:]:
    ev=[json.loads(l) for l in open(B+run+'/scenario.jsonl',encoding='utf-8') if l.strip()]
    ph={x['name']:x['qpc_ticks'] for x in ev if x['event'] in('phase','checkpoint','finish','setup')}
    if 'flight' not in ph: print(run,'no flight'); continue
    b=ph['flight']; hz=ev[0]['qpc_hz']; rows=list(csv.DictReader(open(B+run+'/presents.csv')))
    e=ph.get('flyover',b+45*hz)
    main=Counter(r['swap_chain'] for r in rows if b<=int(r['qpc_ticks'])<e).most_common(1)[0][0]
    q=[int(r['qpc_ticks']) for r in rows if r['swap_chain']==main and b-3*hz<=int(r['qpc_ticks'])<e]
    real=[((q[i+2]-b)/hz,(q[i+2]-q[i])*1e3/hz) for i in range(0,len(q)-2,2)]
    first=[x for x in real if 0<=x[0]<S]; rest=[x[1] for x in real if x[0]>=S]
    print(f"{run} first {S:.0f}s worst {max(x[1] for x in first):5.1f}, rest worst {max(rest):5.1f} | "+' '.join(f'{t:.2f}s:{m:.0f}' for t,m in real if t<S and m>L))
