import re
base = set(re.findall(r"VICTORY_[A-Z_]+='[^']*'", open(r'@WORK@\victory-cache\scripts\launch_r94.ps1', encoding='utf-8').read()))
for n in [95, 96, 97, 98, 99, 100, 101, 102, 103]:
    d = open(r'@WORK@\victory-cache\scripts\launch_r%d.ps1' % n, encoding='utf-8').read()
    cur = set(re.findall(r"VICTORY_[A-Z_]+='[^']*'", d))
    added = sorted(x.split('=')[0] for x in cur - base)
    changed = []
    for x in cur & base:
        pass
    # find value differences on same keys
    import collections
    bd = dict(x.split('=', 1) for x in base)
    cd = dict(x.split('=', 1) for x in cur)
    diffs = ['%s: %s->%s' % (k, bd[k], cd[k]) for k in bd if k in cd and bd[k] != cd[k]]
    print(n, 'ADD:', added, 'CHG:', diffs if diffs else 'none')
