import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run167.err', encoding='utf-8', errors='replace').read())
i = txt.find('BacktraceBreakpad')
pre = txt[:i].splitlines()
print('--- last 15 title/victory lines before crash ---')
for l in pre[-15:]:
    print(' ', l[:220])
print('--- exception/fault mentions ---')
for l in txt.splitlines():
    if re.search(r'exception|fault|access viol|0xc000', l, re.I):
        print(' ', l[:220])
        break
