import json
from collections import Counter, defaultdict
d = json.load(open(r'@WORK@\victory-cache\logs\run173-timeline.txt', encoding='utf-8'))
evs = d['traceEvents'] if isinstance(d, dict) else d
names = {}
for e in evs:
    if e.get('ph') == 'M' and e.get('name') == 'thread_name':
        names[e.get('tid')] = e.get('args', {}).get('name', '?')
targets = {tid:n for tid,n in names.items() if n in ('victory-submit','victory-relay','victory-late-wait','victory-aside','victory-heap-sync')}
print(targets)
per = defaultdict(list)
for e in evs:
    if e.get('ph') != 'X':
        continue
    tid = e.get('tid')
    if tid in targets:
        per[tid].append((e.get('ts',0), e.get('dur',0), (e.get('name') or '')[:90]))
def exclusive(spans):
    ev=[]
    for s,dur,n in spans:
        if dur<=0: continue
        ev.append((s,1,n)); ev.append((s+dur,-1,n))
    ev.sort(key=lambda x:(x[0],x[1]))
    stack=[]; last=None; exc=Counter(); inc=Counter(); cnt=Counter()
    # for incl we need per-span totals separately
    for s,dur,n in spans:
        if dur>0:
            inc[n]+=dur; cnt[n]+=1
    for t,typ,n in ev:
        if last is not None and stack and t>last:
            exc[stack[-1]]+=(t-last)
        if typ==1:
            stack.append(n)
        else:
            for i in range(len(stack)-1,-1,-1):
                if stack[i]==n:
                    del stack[i]; break
        last=t
    return exc, inc, cnt
for tid,n in targets.items():
    exc,inc,cnt = exclusive(per[tid])
    tot_exc = sum(exc.values())
    print('== %s tid %d spans %d total-excl %.1f ms' % (n, tid, len(per[tid]), tot_exc/1000))
    for name,us in exc.most_common(20):
        print('   excl %8.1f ms  incl %8.1f ms  n=%5d  %s' % (us/1000, inc[name]/1000, cnt[name], name[:95]))
    print()
print('done')
