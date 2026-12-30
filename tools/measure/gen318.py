src = open(r'@WORK@\victory-cache\scripts\launch_r316.ps1', encoding='utf-8-sig').read()
k = "VICTORY_PRELUDE_UPLOAD='1';"
assert src.count(k) == 1
out = src.replace(k, k + " VICTORY_BVH_INPUT_SKIP='0';")
out = out.replace('run316', 'run318').replace('r316', 'r318').replace('#316', '#318')
lines = out.split('\n')
lines[0] = '# R318: R316 (guard+prelude) + VICTORY_BVH_INPUT_SKIP=0 (the 4 skinning computes 3cf39f44/904e7a51/82a2ad6d/e06a21f1 run again; suspect ped skin/tattoo bake). Decal + spikes check.'
open(r'@WORK@\victory-cache\scripts\launch_r318.ps1', 'w', encoding='utf-8-sig').write('\n'.join(lines))
print('ok')
