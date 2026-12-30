import subprocess
for i in range(3):
    r = subprocess.run(['cargo', 'test', '-p', 'victory-gpu', '--locked', '--lib', '--',
                        'no_write_is_lost_with_port_7'],
                       capture_output=True, text=True,
                       cwd=r'@WORK@\victory-fork-privado-AMD-BR-main')
    out = r.stdout + r.stderr
    line = [l for l in out.splitlines() if l.startswith('test result')]
    print('run %d:' % i, line[0] if line else out[-300:])
