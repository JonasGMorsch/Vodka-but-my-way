import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run145.err', encoding='utf-8', errors='replace').read())
lines = list(dict.fromkeys(l.strip() for l in txt.splitlines() if 'split' in l.lower() and ('submit' in l.lower() or 'part' in l.lower() or 'ms' in l)))
print('split-ish lines:', len(lines))
for l in lines[-6:]:
    print(' ', l[:300])
