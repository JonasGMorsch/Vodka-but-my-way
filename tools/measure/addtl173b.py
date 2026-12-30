p = r'@WORK@\victory-cache\scripts\launch_r173.ps1'
d = open(p, encoding='utf-8').read()
anchor = "VICTORY_AMBIENT_AIR='1.5';"
assert anchor in d
d = d.replace(anchor, anchor + " VICTORY_TIMELINE='150,8,@WORK@\\victory-cache\\logs\\run173-timeline.txt';")
open(p, 'w', encoding='utf-8').write(d)
print('env:', 'run173-timeline.txt' in open(p, encoding='utf-8').read())
