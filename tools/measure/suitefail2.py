import subprocess, re
r = subprocess.run(['cargo', 'test', '-p', 'victory-gpu', '--locked', '--lib'],
                   capture_output=True, text=True,
                   cwd=r'@WORK@\victory-fork-privado-AMD-BR-main')
out = r.stdout + r.stderr
for l in out.splitlines():
    if 'FAILED' in l or 'panicked' in l:
        print(l[:220])
i = out.find('test result: FAILED')
print('----')
print(out[i-200:i+300] if i >= 0 else 'no FAILED summary?! tail: ' + out[-500:])
