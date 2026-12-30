d = open(r'@WORK@\victory-cache\scripts\launch_r173.ps1', encoding='utf-8').read()
for l in d.splitlines():
    s = l.strip()
    if s.startswith('$E =') or (s.startswith('VICTORY_') and '=' in s and 'Keys' not in s):
        print(s[:200])
