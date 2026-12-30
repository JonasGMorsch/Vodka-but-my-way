import json
from collections import defaultdict
d = json.load(open(r'@WORK@\victory-cache\logs\run173-timeline.txt', encoding='utf-8'))
evs = d['traceEvents'] if isinstance(d, dict) else d
syscalls = defaultdict(lambda: [0, 0])
for e in evs:
    n = (e.get('name') or '')
    ln = n.lower()
    if e.get('ph') == 'X' and any(k in ln for k in ['waitforsingleobject', 'seteventoncompletion', 'signal', 'executcommandlists', 'getwritewatch', 'wait', 'fence', 'reset', 'close', 'create']):
        syscalls[n][0] += e.get('dur', 0)
        syscalls[n][1] += 1
tot = sum(v[0] for v in syscalls.values())
print('syscall-ish spans total: %d us' % tot)
for n, (t, c) in sorted(syscalls.items(), key=lambda x: -x[1][0])[:20]:
    print('  %8d us x%-5d  %s' % (t, c, n[:90]))
