import re
for nn in ['runL1b', 'run141']:
    txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\%s.err' % nn, encoding='utf-8', errors='replace').read())
    print('=== %s' % nn)
    for l in txt.splitlines():
        if 'renderer port 1' in l and ('regions' in l or 'in place' in l):
            print('  ', l.strip()[:280])
            break
    for l in txt.splitlines():
        if 'renderer port 5' in l and 'per frame' in l:
            print('  ', l.strip()[:280])
            break
    for l in txt.splitlines():
        if 'copies wide' in l or 'per frame on the CPU' in l:
            pass
    # inplace line
    for l in txt.splitlines():
        if 'victory_gpu::inplace:' in l and 'title memory in place' in l:
            print('  ', l.strip()[:280])
            break
