d = open(r'@WORK@\victory-cache\scripts\launch_r170.ps1', encoding='utf-8').read()
print('ENV-SET LOD=1:', "VICTORY_LEVELS_ON_DEMAND='1'" in d)
for l in d.splitlines():
    if 'LEVELS_ON_DEMAND=' in l and 'Keys' not in l:
        print('SETLINE:', l.strip()[:150])
