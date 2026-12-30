p = r'@WORK@\victory-cache\scripts\launch_r173.ps1'
d = open(p, encoding='utf-8').read()
print('has TIMELINE env:', 'VICTORY_TIMELINE' in d)
print('has diag:', 'target\\diag' in d)
