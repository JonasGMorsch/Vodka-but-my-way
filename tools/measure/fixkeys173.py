import re
p = r'@WORK@\victory-cache\scripts\launch_r173.ps1'
d = open(p, encoding='utf-8').read()
m = re.search(r"\$Keys = @\(.*?\)", d, re.DOTALL)
print('BEFORE:', m.group(0)[-120:])
fixed = re.sub(r"'VICTORY_WIDE_SPIN''VICTORY_TIMELINE',\)", "'VICTORY_WIDE_SPIN','VICTORY_TIMELINE')", m.group(0))
d = d.replace(m.group(0), fixed)
m2 = re.search(r"\$Keys = @\(.*?\)", d, re.DOTALL)
print('AFTER:', m2.group(0)[-120:])
open(p, 'w', encoding='utf-8').write(d)
