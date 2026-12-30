import re
for n, keys in [(97, ['BVH_INPUT_SKIP']), (100, ['LAND_THREADS']), (94, [])]:
    d = open(r'@WORK@\victory-cache\scripts\launch_r%d.ps1' % n, encoding='utf-8').read()
    found = {}
    for k in keys + ['NEUTRAL_EYES', 'TRANSLUCENT', 'POOL_SECTIONS']:
        m = re.findall(r'VICTORY_%s=\'([^\']*)\'' % k, d)
        if m: found[k] = m
    print(n, found, 'runrefs:', d.count('run%d.' % n))
