import re
for n in [70, 71, 72]:
    try:
        d = open(r'@WORK@\victory-cache\logs\run%d.err' % n, encoding='utf-8', errors='replace').read()
    except FileNotFoundError:
        print(n, 'NO LOG YET'); continue
    txt = re.sub(r'\x1b\[[0-9;]*m', '', d)
    last = ''
    for l in txt.splitlines():
        if 'preparing per frame, the submitting thread' in l: last = l.strip()
    print('=== RUN', n, '===')
    print(last[:1400] if last else 'NO PREP LINE')
    print()
