B = chr(92)
src = open(B.join(['D:', 'Games', 'work', 'victory-cache', 'scripts', 'launch_r316.ps1']), encoding='utf-8-sig').read()
def rep(a, b):
    global src
    assert src.count(a) == 1, a
    src = src.replace(a, b)
fresh = B.join(['D:', 'Games', 'work', 'victory-cache-fresh319'])
rep("VICTORY_CACHE_DIR=$Cache;", "VICTORY_CACHE_DIR='" + fresh + "';")
rep("$menuSamples -ge 3", "$menuSamples -ge 25")
rep("$transitSamples -ge 10", "$transitSamples -ge 30")
out = src.replace('run316', 'run319').replace('r316', 'r319').replace('#316', '#319')
lines = out.split('\n')
lines[0] = '# R319: R316 (guard+prelude) with a FRESH EMPTY cache dir (victory-cache-fresh319: shaders + pipeline library rebuilt). Stale-cache test (user idea). Boot/transit kill rules widened.'
open(B.join(['D:', 'Games', 'work', 'victory-cache', 'scripts', 'launch_r319.ps1']), 'w', encoding='utf-8-sig').write('\n'.join(lines))
print('ok')
