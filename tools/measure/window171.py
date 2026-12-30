import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run171.err', encoding='utf-8', errors='replace').read())
want = ['submissions sent', 'of the waiting fo', 'queue::behind', 'list::thin', 'title buffer copi',
        'card_steps', 'title bytes put', 'heap-sync', 'heap sync', 'records', 'watch', 'journal',
        'refresh', 'snapshot', 'sending', 'landing per frame', 'landed per frame']
by_ts = {}
for l in txt.splitlines():
    m = re.search(r'T(\d\d:\d\d:\d\d)', l)
    if not m:
        continue
    s = l.strip()
    for w in want:
        if w in s:
            by_ts.setdefault(m.group(1), []).append(s)
            break
ts = sorted(by_ts)[-2]
print('=== window', ts, '===')
for s in by_ts[ts]:
    print(s[:330])
    print()
