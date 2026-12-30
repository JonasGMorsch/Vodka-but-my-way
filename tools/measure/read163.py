d = open(r'@WORK@\victory-cache\scripts\launch_r163.ps1', encoding='utf-8').read()
for l in d.splitlines():
    s = l.strip()
    if 'RUN #' in s or 'usageloop' in s and '-Run' in s or ('VICTORY_' in s and '=' in s and 'Keys' not in s and 'clear' not in s.lower()):
        print(s[:250])
