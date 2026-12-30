import subprocess
r = subprocess.run(['powershell', '-NoProfile', '-Command', 'Get-Process victory -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Id'],
                   capture_output=True, text=True)
print('victory pids:', r.stdout.strip() or 'NONE (gpu free)')
