import csv, statistics
from collections import defaultdict
rows = list(csv.DictReader(open(r'@WORK@\victory-cache\logs\run171.threads.csv', encoding='utf-8', errors='replace')))
print('samples:', len(rows), 'cols:', [c for c in rows[0].keys()][:12] if rows else [])
cpu = defaultdict(list)
for r in rows:
    for k, v in r.items():
        if k in ('t', 'time', 'TOTAL') or not k:
            continue
        try:
            cpu[k].append(float(v))
        except (ValueError, TypeError):
            pass
med = lambda v: round(statistics.median(v), 1)
tot = sorted(((med(v), k, round(sum(v)/len(v), 1), max(v)) for k, v in cpu.items() if v), reverse=True)
print('--- top threads by median CPU% ---')
for m, k, mean, mx in tot[:18]:
    print('  med %5s mean %5s max %5s  %s' % (m, mean, mx, k[:60]))
