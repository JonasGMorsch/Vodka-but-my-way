base = open(r'@WORK@\victory-cache\scripts\launch_r71.ps1', encoding='utf-8').read()
runs = [(73, 'BATCH=2 + wide-copies binary (smoke GATE)'),
        (74, 'BATCH=2 + wide-copies (median 1/2)'),
        (75, 'BATCH=2 + wide-copies (median 2/2)')]
for n, label in runs:
    s = base.replace('launch_r71', 'launch_r%d' % n)
    s = s.replace('# R71:', '# R%d:' % n)
    s = s.replace('RUN #71 start (BATCH=2 median 2/3)', 'RUN #%d start (%s)' % (n, label))
    s = s.replace('run71.', 'run%d.' % n)
    s = s.replace('RUN#71', 'RUN#%d' % n)
    open(r'@WORK@\victory-cache\scripts\launch_r%d.ps1' % n, 'w', encoding='utf-8').write(s)
    print('wrote', n)
