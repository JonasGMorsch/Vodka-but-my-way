p = r'@WORK@\victory-cache\scripts\launch_r173.ps1'
d = open(p, encoding='utf-8').read()
# 1. Keys: append TIMELINE key (find the Keys array end pattern used in r142: last key before closing)
import re
m = re.search(r"\$Keys = @\((.*?)\)", d)
assert m, 'keys not found'
keys = m.group(1)
if "'VICTORY_TIMELINE'" not in keys:
    d = d.replace(m.group(0), "$Keys = @(" + keys + "'VICTORY_TIMELINE',)")
# 2. $E: add TIMELINE assignment next to COPY_BESIDE if present else at end of E hashtable line
if "VICTORY_TIMELINE=" not in d:
    if "VICTORY_COPY_BESIDE='1';" in d:
        d = d.replace("VICTORY_COPY_BESIDE='1';",
                      "VICTORY_COPY_BESIDE='1'; VICTORY_TIMELINE='150,8,@WORK@\\victory-cache\\logs\\run173-timeline.txt';")
    else:
        print('NO COPY_BESIDE anchor')
open(p, 'w', encoding='utf-8').write(d)
print('keys:', "'VICTORY_TIMELINE'" in d, '| env:', 'run173-timeline.txt' in d)
