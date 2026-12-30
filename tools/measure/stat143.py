lines = open(r'@WORK@\victory-cache\setup-log.txt', encoding='utf-8', errors='replace').read().splitlines()
for l in lines[-6:]:
    print(l)
import subprocess
r = subprocess.run(['powershell', '-NoProfile', '-Command', 'Get-Process victory -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Id'], capture_output=True, text=True)
print('victory pids:', r.stdout.strip() or 'NONE (gpu free)')
