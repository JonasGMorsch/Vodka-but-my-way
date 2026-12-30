import subprocess
for i in range(2):
    r = subprocess.run(['cargo', 'test', '-p', 'victory-gpu', '--locked', '--lib', '--', 'watch::'],
                       capture_output=True, text=True,
                       cwd=r'@WORK@\victory-fork-privado-AMD-BR-main')
    out = r.stdout + r.stderr
    line = [l for l in out.splitlines() if l.startswith('test result')]
    bad = [l for l in out.splitlines() if 'FAILED' in l]
    print('run %d:' % i, line[0] if line else out[-300:], bad[:3])
