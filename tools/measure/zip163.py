import zipfile, pathlib
base = pathlib.Path(r'@WORK@\to-team\r163-vram-20261129')
zp = pathlib.Path(r'@WORK@\to-team\r163-vram-20261129.zip')
if zp.exists():
    zp.unlink()
with zipfile.ZipFile(zp, 'w', zipfile.ZIP_DEFLATED, compresslevel=6) as z:
    for p in sorted(base.rglob('*')):
        if p.is_file():
            z.write(p, p.relative_to(base.parent))
print('zip MB:', zp.stat().st_size // 1000000)
import subprocess
r = subprocess.run(['powershell', '-NoProfile', '-Command',
                    "(Get-FileHash '@WORK@\\to-team\\r163-vram-20261129.zip' -Algorithm SHA256).Hash"],
                   capture_output=True, text=True)
print('sha256:', r.stdout.strip())
