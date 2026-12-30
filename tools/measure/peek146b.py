import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run146.err', encoding='utf-8', errors='replace').read())
hits = list(dict.fromkeys(l.strip() for l in txt.splitlines() if 'queue2:' in l))
print('queue2 lines:', len(hits))
for h in hits[-3:]:
    print(h[:600])
    print()
