d = open(r'@WORK@\victory-cache\scripts\launch_r142.ps1', encoding='utf-8').read()
for l in d.splitlines():
    if 'TIMELINE' in l:
        print(l.strip()[:220])
