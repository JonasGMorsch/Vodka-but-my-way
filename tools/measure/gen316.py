src = open(r'@WORK@\victory-cache\scripts\launch_r312.ps1', encoding='utf-8-sig').read()
key = "VICTORY_TEXTURE_NO_WAIT='1';"
assert src.count(key) == 1
out = src.replace(key, key + " VICTORY_PRELUDE_UPLOAD='1';")
out = out.replace('run312', 'run316').replace('r312', 'r316').replace('#312', '#316')
lines = out.split('\n')
lines[0] = '# R316: R312 env + VICTORY_PRELUDE_UPLOAD=1 + new UPLOAD_GUARD port (guest LEONIDA_UPLOAD_GUARD, default on): decoration bake copy not overwritten by a prelude upload from another list. Decal check.'
open(r'@WORK@\victory-cache\scripts\launch_r316.ps1', 'w', encoding='utf-8-sig').write('\n'.join(lines))
print('ok')
