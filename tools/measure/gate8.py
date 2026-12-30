import subprocess
r = subprocess.run(['cargo', 'test', '-p', 'victory-gpu', '--locked', '--lib', '--', '--test-threads=8'],
                   capture_output=True, text=True,
                   cwd=r'@WORK@\victory-fork-privado-AMD-BR-main')
out = r.stdout + r.stderr
for l in out.splitlines():
    if l.startswith('test result') or 'FAILED' in l:
        print(l[:160])
