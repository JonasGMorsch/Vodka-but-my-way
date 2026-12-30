import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run173.err', encoding='utf-8', errors='replace').read())
for l in txt.splitlines():
    if 'prepared together' in l or 'JOINED' in l or 'joined' in l.lower():
        print(l.strip()[:400])
        break
for l in txt.splitlines():
    if 'submissions prepared by a thread' in l:
        print('B:', l.strip()[:300])
        break
