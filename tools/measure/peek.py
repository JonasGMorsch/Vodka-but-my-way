# 12/27: the finished drives of a running sweep, one line each. usage: py -3.11 peek.py <tag>
import sys,re
sys.path.insert(0,'@WORK@/victory-cache/scripts'); import metrics_direct as M
import time
T=open('@WORK@/GTA6/PrivateBuildV6/logs/ab-interleave.txt','rb').read().replace(b'\x00',b'').decode('utf-8','replace')
for lab,run in re.findall(r'('+sys.argv[1]+r'\d*-\d+-\w+) exit=0 run=(\S+)',T)[-int(sys.argv[2]) if len(sys.argv)>2 else -24:]:
    try: r=M.parse_run(run,lab,lab)
    except Exception as e: print(lab,run,'?',repr(e)[:80]); continue
    print('%-14s fps %.1f  1%% %.1f  0.1%% %.1f  longest %.0f >50: %d  CPU %.0f ms %.0f W busiest %.0f%%  card %.0f W %.0f%%'%(lab,r['fps'],r['low1'],r['low01'],r['max'],r['gt50'],r.get('cpu_ms',0),r.get('cpu_w',0),r.get('busiest',0),r.get('gpu_w',0),r.get('gpu_core',0)))
