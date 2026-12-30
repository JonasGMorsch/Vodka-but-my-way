import re
d = open(r'@WORK@\victory-cache\logs\run73.err', encoding='utf-8', errors='replace').read()
txt = re.sub(r'\x1b\[[0-9;]*m', '', d)
# collect distinct wait/stat line templates (last occurrence each)
last = {}
for l in txt.splitlines():
    s = l.strip()
    if 'waiting for' in s or 'waited' in s or ' waits' in s or 'stood waiting' in s:
        core = re.sub(r'[\d.]+', '#', s[:150])
        last[core] = s[:400]
print('UNIQUE WAIT LINES:', len(last))
for k in sorted(last)[:50]:
    print('###', last[k][:330])
