import re
src = open(r'@WORK@\victory-cache\scripts\launch_r312.ps1', encoding='utf-8-sig').read()
out, n = re.subn(r"VICTORY_OUTPUT='[^']*';?\s*", '', src); print('OUTPUT', n)
out = out.replace('run312', 'run315').replace('r312', 'r315').replace('#312', '#315')
lines = out.split('\n')
lines[0] = '# R315: R312 env MINUS VICTORY_OUTPUT=1280x720 (title default output, 1080p as guest05 which shows the INMATE vest text). Decal check.'
open(r'@WORK@\victory-cache\scripts\launch_r315.ps1', 'w', encoding='utf-8-sig').write('\n'.join(lines))
