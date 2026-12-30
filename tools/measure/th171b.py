import csv, statistics
from collections import defaultdict
rows = list(csv.DictReader(open(r'@WORK@\victory-cache\logs\run171.threads.csv', encoding='utf-8', errors='replace')))
cpu = defaultdict(list)
for r in rows:
    try:
        cpu[r['name'] or '(unnamed title)'].append(float(r['pct']))
    except (ValueError, TypeError, KeyError):
        pass
med = lambda v: round(statistics.median(v), 1)
tot = sorted(((med(v), round(sum(v)/len(v), 1), len(v), k) for k, v in cpu.items() if v), reverse=True)
print('--- threads by median CPU pct, samples=%d ---' % len(rows))
for m, mean, n, k in tot[:20]:
    print('  med %6s mean %6s n=%5d  %s' % (m, mean, n, k[:60]))
