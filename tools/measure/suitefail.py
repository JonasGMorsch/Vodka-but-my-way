import subprocess
r = subprocess.run(['cargo', 'test', '-p', 'victory-gpu', '--locked', '--lib'],
                   capture_output=True, text=True,
                   cwd=r'@WORK@\victory-fork-privado-AMD-BR-main')
out = r.stdout + r.stderr
i = out.find('failures:')
print(out[i:i+1500] if i >= 0 else out[-1500:])
