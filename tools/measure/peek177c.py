import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run177.err', encoding='utf-8', errors='replace').read())
for pat in ['at presents', 'for room in the line', 'waited for the card', 'nothing of ours queued']:
    hits = list(dict.fromkeys(l.strip() for l in txt.splitlines() if pat in l))
    print('== %s (%d)' % (pat, len(hits)))
    for h in hits[-2:]:
        print('   ', h[:260])
