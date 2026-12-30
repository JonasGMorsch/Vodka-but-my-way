"""Card times of a bench tag's drives, last 9 blocks: total, copy waits, idle kinds, copies already done. usage: py -3 -I cardsum.py <tag>"""
import re,sys
B='@WORK@/GTA6/PrivateBuildV6/'; I=open(B+'logs/ab-interleave.txt','rb').read().replace(b'\0',b'').decode('utf-8','replace')
for n,r in re.findall(r'(?m)^(%s-\S+) .*?run=(\S+)'%re.escape(sys.argv[1]),I):
    t=open(B+'benchmarks/'+r+'/victory.log',encoding='utf-8',errors='replace').read(); L=[l for l in t.splitlines() if "card's time by what ran" in l][-9:]
    f=lambda p:sum(float(m[1]) if (m:=re.search(p+r' ([0-9.]+)',l)) else 0 for l in L)/max(1,len(L))
    e=re.findall(r'(heap early idle|owned early): .*?total_calls=(\d+).*?total_mb=([0-9.]+)',t); q=re.findall(r'the copy queue per frame: .*',t)[-6:]
    w=[re.search(r'host submissions put behind it ([0-9.]+), of them ([0-9.]+)',x) for x in q]
    print(n,'card %.2f | copy-wait %.2f | sent, not begun, no wait %.2f | not yet sent %.2f | after present %.2f | between lists %.2f'%(f('graphics queue'),f('behind a wait for the copy queue'),f('no wait put on the queue'),f('a submission not yet sent'),f("after layer: the present's copy"),f('between lists')),'| waits a frame %.1f, still running %.1f'%(sum(float(x[1]) for x in w)/len(w),sum(float(x[2]) for x in w)/len(w)) if w else '',dict((k,(c,m)) for k,c,m in e))
