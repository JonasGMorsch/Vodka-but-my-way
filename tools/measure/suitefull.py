import subprocess
with open(r'@WORK@\victory-cache\logs\suite.log', 'w', encoding='utf-8') as f:
    r = subprocess.run(['cargo', 'test', '-p', 'victory-gpu', '--locked', '--lib'],
                       capture_output=True, text=True,
                       cwd=r'@WORK@\victory-fork-privado-AMD-BR-main')
    f.write(r.stdout + r.stderr)
    f.write('\nEXIT=%d\n' % r.returncode)
print('done, scanning...')
out = open(r'@WORK@\victory-cache\logs\suite.log', encoding='utf-8', errors='replace').read()
for l in out.splitlines():
    if 'FAILED' in l or 'panicked' in l or l.startswith('test result'):
        print(l[:240])
