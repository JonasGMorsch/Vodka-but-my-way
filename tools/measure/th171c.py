import csv, statistics
from collections import defaultdict
rows = list(csv.DictReader(open(r'@WORK@\victory-cache\logs\run171.threads.csv', encoding='utf-8', errors='replace')))
cpu = defaultdict(list)
for r in rows:
    n = (r['name'] or '').strip()
    if not n or n.startswith('_TOTAL'):
        continue
    try:
        cpu[n].append(float(r['pct']))
    except (ValueError, TypeError):
        pass
med = lambda v: round(statistics.median(v), 1)
tot = sorted(((med(v), round(sum(v)/len(v), 1), len(v), k) for k, v in cpu.items() if len(v) > 5), reverse=True)
print('named-thread medians:')
for m, mean, n, k in tot[:24]:
    print('  med %6s mean %6s n=%4d  %s' % (m, mean, n, k[:60]))
